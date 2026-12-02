use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY;
use crate::models::{Project, User};
use crate::support::tenancy::TenantContext;

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let active: Option<i64> = session.get(ACTIVE_ORGANIZATION_KEY);
    let tenant = TenantContext::active_for_user(&user, active).await?;
    let projects = Project::query()
        .filter(Project::organization_id.eq(tenant.organization.id))
        .order_by(Project::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Dashboard", props! { "name" => &user.name, projects }))
}
