use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::{AuditLog, Organization, Subscription, User};

/// Platform administration (SPEC-016 slice). Distinct from organization
/// roles: only explicit global platform admins may enter, everyone else
/// gets a 404 so the surface is not disclosed.
fn require_platform_admin(user: &User) -> laravel::Result<()> {
    if !user.is_platform_admin {
        laravel::abort!(404);
    }

    Ok(())
}

pub async fn overview(user: Authenticated<User>) -> laravel::Result<Page> {
    require_platform_admin(&user)?;

    let organizations = Organization::query().count().await?;
    let users = User::query().count().await?;
    let active_subscriptions = Subscription::query()
        .filter(Subscription::status.eq("active") | Subscription::status.eq("trialing"))
        .count()
        .await?;
    let recent_audit = AuditLog::query().order_by(AuditLog::id.desc()).limit(10).get().await?;

    Ok(inertia::render(
        "Admin/Index",
        props! {
            organizations,
            users,
            active_subscriptions,
            recent_audit,
        },
    ))
}

pub async fn audit(user: Authenticated<User>) -> laravel::Result<Page> {
    require_platform_admin(&user)?;

    let logs = AuditLog::query().order_by(AuditLog::id.desc()).limit(100).get().await?;

    Ok(inertia::render("Admin/Audit", props! { logs }))
}
