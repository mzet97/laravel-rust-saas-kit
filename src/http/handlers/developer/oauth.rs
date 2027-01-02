//! Browser consent and client credential endpoints.

use std::collections::BTreeMap;

use laravel::http::client::reqwest::Url;
use laravel::http::middleware::Throttle;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::actions::developer::oauth::{self, Authorization, Exchange};
use crate::models::User;

/// Mount in the Kit's session, anti-CSRF and MFA web stack.
pub fn web(route: &mut Router) {
    route
        .middleware(Throttle::per_minute(30).bucket("developer-oauth-web"))
        .group(|route| {
            route.post("/developer/clients", create_client);
            route.post("/developer/clients/{id}/rotate", rotate);
            route.post("/developer/clients/{id}/revoke", revoke_client);
            route.get("/developer/authorize", consent);
            route.post("/developer/authorize", decide);
        });
}

/// The API router adds its own /api prefix.
pub fn api(route: &mut Router) {
    route
        .middleware(Throttle::per_minute(60).bucket("developer-oauth-token"))
        .group(|route| {
            route.post("/platform/oauth/token", token);
            route.post("/platform/oauth/revoke", revoke_token);
        });
}

fn protected(response: impl IntoResponse) -> Response {
    response.with_headers([
        ("cache-control", "no-store, private"),
        ("pragma", "no-cache"),
        ("referrer-policy", "no-referrer"),
    ])
}

// Decode opaque values from the original bytes. The ordinary trimmed web form input
// would change client secrets, state and exact redirect URIs before comparison.
fn fields<T: DeserializeOwned>(encoded: &str) -> laravel::Result<T> {
    if encoded.len() > 8192 || encoded.contains(['\r', '\n', '\t']) {
        laravel::abort!(400);
    }
    let mut url = Url::parse("http://127.0.0.1/")?;
    url.set_query(Some(encoded));
    let mut pairs = BTreeMap::new();
    for (key, value) in url.query_pairs() {
        if key.is_empty() || key.len() > 64 || pairs.len() >= 16 || pairs.insert(key, value).is_some() {
            laravel::abort!(400);
        }
    }
    serde_json::from_value(serde_json::to_value(pairs)?).map_err(|_| laravel::abort(400))
}

fn body<T: DeserializeOwned>(request: &Request) -> laravel::Result<T> {
    if request.uri().query().is_some() {
        laravel::abort!(400);
    }
    let bytes = request.content().filter(|b| b.len() <= 8192).or_abort(400)?;
    let mime = request
        .header("content-type")
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default()
        .trim();
    if mime.eq_ignore_ascii_case("application/json") {
        serde_json::from_slice(bytes).map_err(|_| laravel::abort(400))
    } else if mime.eq_ignore_ascii_case("application/x-www-form-urlencoded") {
        fields(std::str::from_utf8(bytes).map_err(|_| laravel::abort(400))?)
    } else {
        Err(laravel::abort(400))
    }
}

#[derive(Deserialize)]
struct NewClient {
    #[serde(deserialize_with = "oauth::integer")]
    app_id: i64,
    environment: String,
    redirect_uri: String,
}

async fn create_client(user: Authenticated<User>, session: Session, request: Request) -> laravel::Result<Response> {
    let input: NewClient = body(&request)?;
    let payload = oauth::create_client(&user, &session, input.app_id, &input.environment, &input.redirect_uri).await?;
    Ok(protected((StatusCode::CREATED, Json(payload))))
}

async fn rotate(user: Authenticated<User>, session: Session, Params(id): Params<i64>) -> laravel::Result<Response> {
    Ok(protected(Json(oauth::change_client(&user, &session, id, true).await?)))
}

async fn revoke_client(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<i64>,
) -> laravel::Result<Response> {
    Ok(protected(Json(oauth::change_client(&user, &session, id, false).await?)))
}

async fn consent(user: Authenticated<User>, session: Session, request: Request) -> laravel::Result<Response> {
    let input: Authorization = fields(request.uri().query().or_abort(400)?)?;
    let (consent_id, screen) = oauth::begin(&user, &session, input).await?;
    let page = inertia::render(
        "Developer/Consent",
        props! {
            consent_id, app_id => screen.app_id, app_name => screen.app_name, kind => screen.kind,
            organization_id => screen.organization_id, organization_name => screen.organization_name,
            branch_id => screen.branch_id, branch_name => screen.branch_name, release_id => screen.release_id,
            version => screen.version, environment => screen.environment, redirect_uri => screen.redirect_uri,
            api_version => screen.api_version, price_minor => screen.price_minor, currency => screen.currency,
            scopes => screen.scopes,
        },
    );
    Ok(protected(page).with_header("x-frame-options", "DENY"))
}

#[derive(Deserialize)]
struct Decision {
    consent_id: String,
    decision: String,
}

async fn decide(user: Authenticated<User>, session: Session, request: Request) -> laravel::Result<Response> {
    let decision: Decision = body(&request)?;
    let approve = match decision.decision.as_str() {
        "approve" => true,
        "deny" => false,
        _ => laravel::abort!(400, "Choose approve or deny."),
    };
    let callback = oauth::decide(&user, &session, &decision.consent_id, approve).await?;
    let response = protected(inertia::location(callback)?);
    if response.status().is_redirection() {
        return Ok(response.with_status(StatusCode::SEE_OTHER));
    }
    Ok(response)
}

async fn token(request: Request) -> laravel::Result<Response> {
    if let Ok(input) = body::<oauth::Renewal>(&request) {
        return reply(oauth::renew(input).await);
    }
    let Ok(input) = body::<Exchange>(&request) else {
        return Ok(error("invalid_request"));
    };
    reply(oauth::exchange(input).await)
}

#[derive(Deserialize)]
struct Revocation {
    client_id: String,
    client_secret: String,
    token: String,
}

async fn revoke_token(request: Request) -> laravel::Result<Response> {
    let Ok(input) = body::<Revocation>(&request) else {
        return Ok(error("invalid_request"));
    };
    if input.token.is_empty() || input.token.len() > 256 {
        return Ok(error("invalid_request"));
    }
    reply(
        oauth::revoke(&input.client_id, &input.client_secret, &input.token)
            .await
            .map(|()| json!({})),
    )
}

fn error(code: &str) -> Response {
    protected((StatusCode::BAD_REQUEST, Json(json!({"error":code}))))
}

fn reply(result: laravel::Result<Value>) -> laravel::Result<Response> {
    match result {
        Ok(payload) => Ok(protected(Json(payload))),
        Err(e) if e.status() == StatusCode::UNAUTHORIZED => Ok(error("invalid_client")),
        Err(e) if e.status() == StatusCode::UNPROCESSABLE_ENTITY => Ok(error("unsupported_grant_type")),
        Err(e) if e.status().is_client_error() => Ok(error("invalid_grant")),
        Err(e) => Err(e),
    }
}
