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
pub async fn show(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let active: Option<i64> = session.get(ACTIVE_ORGANIZATION_KEY);
    let tenant = TenantContext::active_for_user(&user, active).await?;
    let projects = Project::query()
        .filter(Project::organization_id.eq(tenant.organization.id))
        .order_by(Project::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! { "name" => &user.name, projects, "organization_id" => tenant.organization.id, "locale" => crate::http::handlers::profile::locale_for(&user).await },
    ))
}

#[laravel::auth::page(home)]
#[cfg(not(feature = "pro"))]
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
