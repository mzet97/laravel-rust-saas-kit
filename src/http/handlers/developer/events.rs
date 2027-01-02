//! Installation-scoped subscription management and delivery history.

use laravel::db;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Value, json};

use crate::actions::developer::{access, events};
use crate::models::app_event::AppEventSubscription;
use crate::support::developer::Grant;

/// Register on the stateless API router, outside the legacy API-token middleware.
pub fn api(route: &mut Router) {
    route
        .prefix(
            "/platform/{version}/organizations/{organization_id}/branches/{branch_id}/installations/{installation_id}",
        )
        .group(|route| {
            route.get("/webhooks", index);
            route.post("/webhooks", store);
            route.delete("/webhooks/{id}", destroy);
            route.get("/deliveries", deliveries);
            route.get("/deliveries/{id}/attempts", attempts);
        });
}

async fn authorize(request: &Request) -> laravel::Result<Grant> {
    access(
        request,
        request.route("version").ok_or_else(|| laravel::abort(404))?,
        request.route_as("organization_id")?,
        request.route_as("branch_id")?,
        request.route_as("installation_id")?,
        "events.manage",
    )
    .await
}

#[laravel::input]
#[validate(anyone)]
struct SubscriptionInput {
    #[validate(required, max_length(128))]
    topic: String,
    #[validate(required, max_length(2048))]
    url: String,
}

async fn store(request: Request) -> laravel::Result<Response> {
    let grant = authorize(&request).await?;
    let input: SubscriptionInput = request.validate().await?;
    let (id, secret) = events::subscribe(&grant, &input.topic, &input.url).await?;
    Ok(Json(json!({"id":id,"secret":secret})).with_header("cache-control", "no-store, private"))
}

async fn index(request: Request) -> laravel::Result<Json<Vec<Value>>> {
    let grant = authorize(&request).await?;
    let subscriptions = AppEventSubscription::query()
        .filter(AppEventSubscription::installation_id.eq(grant.installation_id))
        .filter(AppEventSubscription::generation.eq(grant.generation))
        .filter(AppEventSubscription::active_slot.is_not_null())
        .order_by(AppEventSubscription::id.desc())
        .limit(32)
        .get()
        .await?;
    Ok(Json(
        subscriptions
            .into_iter()
            .map(|s| json!({"id":s.id,"topic":s.topic,"url":s.url}))
            .collect(),
    ))
}

async fn destroy(request: Request) -> laravel::Result<Json<Value>> {
    let grant = authorize(&request).await?;
    let id = request.route_as("id")?;
    events::unsubscribe(&grant, id).await?;
    Ok(Json(json!({"deleted":1})))
}

#[derive(db::FromRow, Serialize)]
struct DeliveryLog {
    id: i64,
    subscription_id: i64,
    event_id: String,
    topic: String,
    status: String,
    attempts: i64,
    response_code: Option<i64>,
    updated_at: Timestamp,
}

async fn deliveries(request: Request) -> laravel::Result<Json<Vec<DeliveryLog>>> {
    let grant = authorize(&request).await?;
    let (installation_id, generation) = (grant.installation_id, grant.generation);
    let rows = db::query!(
        "SELECT d.id, d.subscription_id, e.event_id, e.topic, d.status, d.attempts,
        d.response_code, d.updated_at FROM app_event_deliveries d
        JOIN app_event_subscriptions s ON s.id = d.subscription_id JOIN app_events e ON e.id = d.app_event_id
        WHERE s.installation_id = {installation_id} AND s.generation = {generation} ORDER BY d.id DESC LIMIT 50"
    )
    .select_as::<DeliveryLog>()
    .await?;
    Ok(Json(rows))
}

#[derive(db::FromRow, Serialize)]
struct AttemptLog {
    attempt: i64,
    status: String,
    response_code: Option<i64>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

async fn attempts(request: Request) -> laravel::Result<Json<Vec<AttemptLog>>> {
    let grant = authorize(&request).await?;
    let (installation_id, generation) = (grant.installation_id, grant.generation);
    let id: i64 = request.route_as("id")?;
    let visible = db::query!(
        "SELECT d.id FROM app_event_deliveries d JOIN app_event_subscriptions s ON s.id = d.subscription_id
        WHERE d.id = {id} AND s.installation_id = {installation_id} AND s.generation = {generation}"
    )
    .scalar::<i64>()
    .await?;
    if visible.is_none() {
        laravel::abort!(404);
    }
    let rows = db::query!("SELECT a.attempt, a.status, a.response_code, a.created_at, a.updated_at FROM app_event_attempts a
        JOIN app_event_deliveries d ON d.id = a.delivery_id JOIN app_event_subscriptions s ON s.id = d.subscription_id
        WHERE d.id = {id} AND s.installation_id = {installation_id} AND s.generation = {generation} ORDER BY a.attempt LIMIT 3")
        .select_as::<AttemptLog>().await?;
    Ok(Json(rows))
}
