use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::actions::audit;
use crate::models::{ApiKey, User};
use crate::support::authorization::Permission;
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
/// New api key.
pub struct NewApiKey {
    #[validate(required, max_length(255))]
    /// Display name.
    pub name: String,
    /// Scopes.
    pub scopes: Option<String>,
    /// Expires in days.
    pub expires_in_days: Option<i64>,
}

/// Hash token.
pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token))
}

fn parse_expiry(expires_in_days: Option<i64>) -> laravel::Result<Option<laravel::time::Timestamp>> {
    match expires_in_days {
        None => Ok(None),
        Some(days) if (1..=3650).contains(&days) => Ok(Some((laravel::now() + days.days()).timestamp())),
        Some(_) => laravel::abort!(422, "expires_in_days must be between 1 and 3650."),
    }
}

/// Index.
pub async fn index(user: Authenticated<User>, request: Request) -> laravel::Result<Json<Vec<ApiKey>>> {
    let tenant = TenantContext::for_api_request(&user, &request).await?;
    if !tenant.can_permission(Permission::ApiManage) {
        laravel::abort!(403, "Your role cannot view API keys.");
    }
    let keys = ApiKey::query()
        .filter(ApiKey::organization_id.eq(tenant.organization.id))
        .order_by(ApiKey::id.desc())
        .get()
        .await?;

    Ok(Json(keys))
}

/// Store.
pub async fn store(
    user: Authenticated<User>,
    form: laravel::validation::ValidRequest<NewApiKey>,
) -> laravel::Result<Response> {
    let (input, request) = form.into_parts();
    let tenant = TenantContext::for_api_request(&user, &request).await?;
    if !tenant.can_permission(Permission::ApiManage) {
        laravel::abort!(403, "Your role cannot manage API keys.");
    }

    let token = format!("sk_{}", laravel::str::random(40));
    let expires_at = parse_expiry(input.expires_in_days)?;

    let key = create!(ApiKey {
        organization: &tenant.organization,
        user: &*user,
        name: &input.name,
        token_hash: hash_token(&token),
        scopes: input.scopes.clone(),
        expires_at: expires_at,
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "api_key.created",
        "api_key",
        Some(key.id),
    )
    .await?;

    // The full token is returned exactly once.
    Ok(Json(json!({
        "id": key.id,
        "name": key.name,
        "token": token,
        "scopes": key.scopes,
        "expires_at": key.expires_at,
    }))
    .with_header("cache-control", "no-store, private"))
}

/// Destroy.
pub async fn destroy(
    user: Authenticated<User>,
    key: ApiKey,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::for_api_request(&user, &request).await?;
    if key.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::ApiManage) {
        laravel::abort!(403, "Your role cannot manage API keys.");
    }

    let key_id = key.id;
    let key = key;
    key.delete().await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "api_key.revoked",
        "api_key",
        Some(key_id),
    )
    .await?;

    Ok(Json(json!({ "revoked": key_id })))
}

// ---- Web page ----

/// Web page.
pub async fn web_page(user: Authenticated<User>, session: Session) -> laravel::Result<laravel::inertia::Page> {
    let tenant = TenantContext::from_session(&user, &session).await?;
    let can_manage = tenant.can_permission(Permission::ApiManage);
    let keys = if can_manage {
        ApiKey::query()
            .filter(ApiKey::organization_id.eq(tenant.organization.id))
            .order_by(ApiKey::id.desc())
            .get()
            .await?
    } else {
        Vec::new()
    };

    Ok(laravel::inertia::render(
        "Settings/ApiKeys",
        laravel::inertia::props! { keys, can_manage, organization => &tenant.organization },
    ))
}

/// Web store.
pub async fn web_store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewApiKey>,
) -> laravel::Result<Response> {
    let tenant = TenantContext::from_session_for_write(&user, &session).await?;
    if !tenant.can_permission(Permission::ApiManage) {
        laravel::abort!(403, "Your role cannot manage API keys.");
    }

    let token = format!("sk_{}", laravel::str::random(40));
    let expires_at = parse_expiry(input.expires_in_days)?;

    let key = create!(ApiKey {
        organization: &tenant.organization,
        user: &*user,
        name: &input.name,
        token_hash: hash_token(&token),
        scopes: input.scopes.clone(),
        expires_at: expires_at,
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "api_key.created",
        "api_key",
        Some(key.id),
    )
    .await?;

    // Shown exactly once, through the one-time status flash with no-store.
    let mut response = Redirect::back()
        .with("status", format!("API key created — copy it now: {token}"))
        .into_response();
    response
        .headers_mut()
        .insert("cache-control", "no-store".parse().expect("valid header"));
    Ok(response)
}

/// Web destroy.
pub async fn web_destroy(user: Authenticated<User>, session: Session, key: ApiKey) -> laravel::Result<Redirect> {
    let tenant = TenantContext::from_session_for_write(&user, &session).await?;
    if key.organization_id != tenant.organization.id {
        laravel::abort!(404);
    }
    if !tenant.can_permission(Permission::ApiManage) {
        laravel::abort!(403, "Your role cannot manage API keys.");
    }

    let key_id = key.id;
    let key = key;
    key.delete().await?;

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "api_key.revoked",
        "api_key",
        Some(key_id),
    )
    .await?;

    Ok(Redirect::back().with("status", "API key revoked."))
}
