use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
#[cfg(feature = "pro")]
use laravel::prelude::*;

use crate::models::{Project, User};

#[cfg(feature = "pro")]
use crate::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY;
#[cfg(feature = "pro")]
use crate::support::tenancy::TenantContext;

#[laravel::auth::page(home)]
#[cfg(feature = "pro")]
/// Show.
pub async fn show(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let active: Option<i64> = session.get(ACTIVE_ORGANIZATION_KEY);
    let tenant = TenantContext::active_for_user(&user, active).await?;
    let projects = Project::query()
        .filter(Project::organization_id.eq(tenant.organization.id))
        .order_by(Project::id.desc())
        .get()
        .await?;

    // Guided 5-minute route: every flag is computed concurrently from live tenant data.
    let org_id = tenant.organization.id;
    let (member_count, file_count, api_key_count, webhook_count, subscription_count) = tokio::try_join!(
        crate::models::OrganizationMembership::query()
            .filter(crate::models::OrganizationMembership::organization_id.eq(org_id))
            .count(),
        crate::models::StoredFile::query()
            .filter(crate::models::StoredFile::organization_id.eq(org_id))
            .count(),
        crate::models::ApiKey::query()
            .filter(crate::models::ApiKey::organization_id.eq(org_id))
            .count(),
        crate::models::WebhookEndpoint::query()
            .filter(crate::models::WebhookEndpoint::organization_id.eq(org_id))
            .count(),
        crate::models::Subscription::query()
            .filter(crate::models::Subscription::organization_id.eq(org_id))
            .count(),
    )?;
    let checklist = serde_json::json!({
        "has_project": !projects.is_empty(),
        "has_member": member_count > 1,
        "has_file": file_count > 0,
        "has_api_key": api_key_count > 0,
        "has_webhook": webhook_count > 0,
        "has_subscription": subscription_count > 0,
    });

    let page = inertia::render(
        "Dashboard",
        props! { "name" => &user.name, projects, checklist, "organization_id" => tenant.organization.id, "locale" => crate::http::handlers::profile::locale_for(&user).await },
    );
    // Shared props run before this handler provisions a first organization. A read fallback
    // for a stale selection must never grant access to the developer dashboard.
    #[cfg(feature = "developer-platform")]
    let page = page.with(
        "developer_platform",
        active.is_none_or(|id| id == org_id) && crate::actions::developer::can_manage(&user, &tenant),
    );
    Ok(page)
}

#[laravel::auth::page(home)]
#[cfg(not(feature = "pro"))]
/// Show.
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let projects = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! { "name" => &user.name, projects, "locale" => crate::http::handlers::profile::locale_for(&user).await },
    ))
}
