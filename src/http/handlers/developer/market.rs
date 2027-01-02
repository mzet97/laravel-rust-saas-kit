//! Session routes for app review, discovery and explicit billing approval.

use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::developer::market;
use crate::models::User;
use crate::support::tenancy::TenantContext;

pub fn web(route: &mut Router) {
    route.post("/developer/releases/{release_id}/submission", submit);
    route.get("/developer/reviews", reviews);
    route.post("/developer/releases/{release_id}/review", review);
    route.post("/developer/apps/{app_id}/suspension", suspension);
    route.get("/developer/marketplace", marketplace);
    route.post("/developer/marketplace/installations", install);
    route.post(
        "/developer/installations/{installation_id}/billing-approval",
        approve_billing,
    );
}

async fn submit(user: Authenticated<User>, session: Session, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    market::submit(&user, &session, id).await?;
    Ok(Json(json!({ "release_id": id, "status": "submitted" })))
}

#[laravel::query]
struct Cursor {
    after: Option<i64>,
}

async fn reviews(user: Authenticated<User>, Query(cursor): Query<Cursor>) -> laravel::Result<Json<Value>> {
    let (rows, next) = market::reviews(&user, cursor.after.unwrap_or(0)).await?;
    Ok(Json(json!({ "reviews": rows, "next_after": next })))
}

#[laravel::input]
#[validate(authenticated)]
struct Review {
    #[validate(required, max_length(7))]
    decision: String,
}

async fn review(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<Review>,
) -> laravel::Result<Json<Value>> {
    let status = market::review(&user, id, &form.decision).await?;
    Ok(Json(json!({ "release_id": id, "status": status })))
}

#[laravel::input]
#[validate(authenticated)]
struct Suspension {
    #[validate(required, max_length(9))]
    status: String,
}

async fn suspension(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<Suspension>,
) -> laravel::Result<Json<Value>> {
    market::suspension(&user, id, &form.status).await?;
    Ok(Json(json!({ "app_id": id, "status": form.status })))
}

#[laravel::query]
struct Discovery {
    after: Option<i64>,
    q: Option<String>,
}

async fn marketplace(_user: Authenticated<User>, Query(cursor): Query<Discovery>) -> laravel::Result<Json<Value>> {
    let search = cursor.q.as_deref().unwrap_or_default().trim();
    if search.chars().count() > 100 || search.chars().any(char::is_control) {
        laravel::abort!(422);
    }
    let (rows, next) = market::marketplace(cursor.after.unwrap_or(0), search).await?;
    Ok(Json(json!({ "apps": rows, "next_after": next })))
}

async fn approve_billing(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<i64>,
    Valid(quote): Valid<market::BillingQuote>,
) -> laravel::Result<Json<Value>> {
    let org = TenantContext::from_session_for_write(&user, &session)
        .await?
        .organization;
    let approval = market::approve_billing(&user, org.id, id, &quote).await?;
    Ok(Json(json!({
        "entitlement_id": approval.id,
        "installation_id": approval.installation_id,
        "release_id": approval.release_id,
        "generation": approval.generation,
        "price_minor": approval.price_minor,
        "currency": approval.currency,
        "developer_minor": approval.developer_minor,
        "platform_minor": approval.platform_minor,
    })))
}

async fn install(
    user: Authenticated<User>,
    session: Session,
    Valid(quote): Valid<market::InstallQuote>,
) -> laravel::Result<Json<Value>> {
    let installed = market::install_listing(&user, &session, quote).await?;
    Ok(Json(
        json!({"installation_id":installed.id,"branch_id":installed.branch_id,"release_id":installed.release_id,"generation":installed.generation,"status":installed.status}),
    ))
}
