use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::models::{User, WebhookDelivery, WebhookEndpoint};
use crate::support::authorization::Permission;
use crate::support::tenancy::TenantContext;
use crate::support::webhooks;

#[laravel::input]
#[validate(authenticated)]
/// New webhook endpoint.
pub struct NewWebhookEndpoint {
    #[validate(required, max_length(2048))]
    /// Url.
    pub url: String,
    /// Events.
    pub events: Option<String>,
}

/// Index.
pub async fn index(user: Authenticated<User>, request: Request) -> laravel::Result<Json<Vec<WebhookEndpoint>>> {
    let tenant = TenantContext::for_api_request(&user, &request).await?;
    if !tenant.can_permission(Permission::WebhooksManage) {
        laravel::abort!(403, "Your role cannot view webhooks.");
    }
    let endpoints = WebhookEndpoint::query()
        .filter(WebhookEndpoint::organization_id.eq(tenant.organization.id))
        .order_by(WebhookEndpoint::id.desc())
        .get()
        .await?;

    Ok(Json(endpoints))
}

/// Store.
pub async fn store(
    user: Authenticated<User>,
    form: laravel::validation::ValidRequest<NewWebhookEndpoint>,
) -> laravel::Result<Response> {
    let (input, request) = form.into_parts();
    let tenant = TenantContext::for_api_request(&user, &request).await?;
    if !tenant.can_permission(Permission::WebhooksManage) {
        laravel::abort!(403, "Your role cannot manage webhooks.");
    }

    if let Err(reason) = webhooks::validate_destination(&input.url) {
        laravel::abort!(422, "{}", reason);
    }

    let secret = format!("whsec_{}", laravel::str::random(32));

    let endpoint = create!(WebhookEndpoint {
        organization: &tenant.organization,
        user: &*user,
        url: &input.url,
        secret_encrypted: &laravel::crypt::encrypt_string(&secret)?,
        events: input.events.clone(),
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "webhook.created",
        "webhook_endpoint",
        Some(endpoint.id),
    )
    .await?;

    Ok(Json(json!({
        "id": endpoint.id,
        "url": endpoint.url,
        "events": endpoint.events,
        "secret": secret,
    }))
    .with_header("cache-control", "no-store, private"))
}

/// Destroy.
pub async fn destroy(
    user: Authenticated<User>,
    endpoint: WebhookEndpoint,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::for_api_request(&user, &request).await?;
    if endpoint.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::WebhooksManage) {
        laravel::abort!(403, "Your role cannot manage webhooks.");
    }

    let endpoint_id = endpoint.id;
    let endpoint = endpoint;
    endpoint.delete().await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "webhook.deleted",
        "webhook_endpoint",
        Some(endpoint_id),
    )
    .await?;

    Ok(Json(json!({ "deleted": endpoint_id })))
}

/// Deliveries.
pub async fn deliveries(
    user: Authenticated<User>,
    endpoint: WebhookEndpoint,
    request: Request,
) -> laravel::Result<Json<Vec<WebhookDelivery>>> {
    let tenant = TenantContext::for_api_request(&user, &request).await?;
    if endpoint.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::WebhooksManage) {
        laravel::abort!(403, "Your role cannot view webhook deliveries.");
    }

    let deliveries = WebhookDelivery::query()
        .filter(WebhookDelivery::webhook_endpoint_id.eq(endpoint.id))
        .order_by(WebhookDelivery::id.desc())
        .limit(50)
        .get()
        .await?;

    Ok(Json(deliveries))
}

// ---- Web page ----

/// Web page.
pub async fn web_page(user: Authenticated<User>, session: Session) -> laravel::Result<laravel::inertia::Page> {
    let tenant = TenantContext::from_session(&user, &session).await?;
    let can_manage = tenant.can_permission(Permission::WebhooksManage);
    let endpoints = if can_manage {
        WebhookEndpoint::query()
            .filter(WebhookEndpoint::organization_id.eq(tenant.organization.id))
            .order_by(WebhookEndpoint::id.desc())
            .get()
            .await?
    } else {
        Vec::new()
    };

    Ok(laravel::inertia::render(
        "Settings/Webhooks",
        laravel::inertia::props! { endpoints, can_manage, organization => &tenant.organization },
    ))
}

/// Web store.
pub async fn web_store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewWebhookEndpoint>,
) -> laravel::Result<Response> {
    let tenant = TenantContext::from_session_for_write(&user, &session).await?;
    if !tenant.can_permission(Permission::WebhooksManage) {
        laravel::abort!(403, "Your role cannot manage webhooks.");
    }
    if let Err(reason) = webhooks::validate_destination(&input.url) {
        laravel::abort!(422, "{}", reason);
    }

    let secret = format!("whsec_{}", laravel::str::random(32));
    let endpoint = create!(WebhookEndpoint {
        organization: &tenant.organization,
        user: &*user,
        url: &input.url,
        secret_encrypted: &laravel::crypt::encrypt_string(&secret)?,
        events: input.events.clone(),
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "webhook.created",
        "webhook_endpoint",
        Some(endpoint.id),
    )
    .await?;

    let mut response = Redirect::back()
        .with(
            "status",
            format!("Webhook created — signing secret (shown once): {secret}"),
        )
        .into_response();
    response
        .headers_mut()
        .insert("cache-control", "no-store".parse().expect("valid header"));
    Ok(response)
}

/// Web destroy.
pub async fn web_destroy(
    user: Authenticated<User>,
    session: Session,
    endpoint: WebhookEndpoint,
) -> laravel::Result<Redirect> {
    let tenant = TenantContext::from_session_for_write(&user, &session).await?;
    if endpoint.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::WebhooksManage) {
        laravel::abort!(403, "Your role cannot manage webhooks.");
    }

    let endpoint_id = endpoint.id;
    let endpoint = endpoint;
    endpoint.delete().await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "webhook.deleted",
        "webhook_endpoint",
        Some(endpoint_id),
    )
    .await?;

    Ok(Redirect::back().with("status", "Webhook endpoint deleted."))
}
