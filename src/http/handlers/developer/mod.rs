//! Session management and installed-app resources have separate routing and authentication.
use laravel::auth::{Authenticate, Authenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

use crate::actions::developer::{self, requests};
use crate::models::User;
use crate::models::developer::AppAction;
use crate::support::developer::{Grant, host};

mod dashboard;
mod events;
mod extensions;
mod market;
mod oauth;
mod registry;

/// Mount session-protected management and consent routes.
pub fn web(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/developer", dashboard::index);
        route.post("/developer/actions/{id}/decision", decision);
        route.get("/developer/extensions/{id}/launch", extensions::launch);
        registry::web(route);
        market::web(route);
        oauth::web(route);
    });
}

/// Mount public descriptions, token endpoints and scoped resources.
pub fn api(route: &mut Router) {
    route.get("/platform/openapi.json", openapi);
    oauth::api(route);
    route.middleware(Throttle::per_minute(600).bucket("developer-resource")).group(|route|{
        route.get("/platform/{version}/organizations/{organization_id}/branches/{branch_id}/installations/{installation_id}",show);
        route.prefix("/platform/{version}/organizations/{organization_id}/branches/{branch_id}/installations/{installation_id}").group(|route|{
            route.get("/actions",index);
            route.post("/actions",store);
            route.get("/actions/{action_id}",proposal);
            route.get("/extensions",extensions::index);
            route.post("/extensions",extensions::store);
            route.delete("/extensions/{id}",extensions::destroy);
            route.post("/launches",extensions::redeem);
        });
        events::api(route);
    });
}

async fn openapi() -> Response {
    include_str!("../../../../specs/032-developer-platform/contracts/openapi.json")
        .with_header("content-type", "application/json")
}

type Target = (String, i64, i64, i64);

async fn authorize(request: &Request, (version, org, branch, id): Target, scope: &str) -> laravel::Result<Grant> {
    developer::access(request, &version, org, branch, id, scope).await
}

async fn show(Params(target): Params<Target>, request: Request) -> laravel::Result<Response> {
    let grant = authorize(&request, target, "installation.read").await?;
    let mut result = json!({
        "installation_id":grant.installation_id,
        "organization_id":grant.organization_id,
        "branch_id":grant.branch_id,
        "api_version":grant.api_version,
        "scopes":grant.scopes.split(' ').collect::<Vec<_>>()
    });
    if grant.api_version == "v2" {
        result["app"] = json!({"id":grant.app_id,"kind":grant.kind,"environment":grant.environment});
    }
    Ok(Json(result).with_header("cache-control", "no-store, private"))
}

async fn index(Params(target): Params<Target>, request: Request) -> laravel::Result<Json<Value>> {
    let grant = authorize(&request, target, "actions.invoke").await?;
    Ok(Json(
        json!({"actions":host().action_names(&grant),"approval_required":true}),
    ))
}

#[laravel::input]
#[validate(anyone)]
struct Proposal {
    #[validate(required, max_length(80))]
    action: String,
    input: Value,
    #[validate(required, max_length(100))]
    idempotency_key: String,
}

async fn store(Params(target): Params<Target>, form: ValidRequest<Proposal>) -> laravel::Result<Json<Value>> {
    let (proposal, request) = form.into_parts();
    let grant = authorize(&request, target, "actions.invoke").await?;
    Ok(Json(
        requests::propose(&grant, &proposal.action, proposal.input, &proposal.idempotency_key).await?,
    ))
}

async fn proposal(
    Params((version, org, branch, installation, id)): Params<(String, i64, i64, i64, i64)>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let grant = authorize(&request, (version, org, branch, installation), "actions.invoke").await?;
    let action = AppAction::first_where(
        AppAction::id.eq(id)
            & AppAction::installation_id.eq(grant.installation_id)
            & AppAction::generation.eq(grant.generation),
    )
    .await?
    .or_abort(404)?;
    if !host()
        .action_named(&action.action)
        .is_some_and(|def| grant.allows(def.scope))
    {
        laravel::abort!(403);
    }
    Ok(Json(requests::public(&action)))
}

#[laravel::input]
#[validate(authenticated)]
struct Decision {
    #[validate(required, max_length(7))]
    decision: String,
}

async fn decision(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<i64>,
    Valid(input): Valid<Decision>,
) -> laravel::Result<Json<Value>> {
    let organization = developer::manager(&user, &session).await?;
    let approve = match input.decision.as_str() {
        "approve" => true,
        "deny" => false,
        _ => laravel::abort!(422),
    };
    Ok(Json(requests::decide(organization, user.id, id, approve).await?))
}
