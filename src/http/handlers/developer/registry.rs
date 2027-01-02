//! Session-authenticated developer authoring and tenant installation management.

use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::developer::{manager, registry};
use crate::models::User;
use crate::models::developer::*;

/// Mount in the protected web group so mutations use the Kit's CSRF and MFA middleware.
pub fn web(route: &mut Router) {
    route.post("/developer/accounts", enroll);
    route.get("/developer/apps", apps);
    route.post("/developer/apps", register);
    route.get("/developer/apps/{app_id}/releases", releases);
    route.post("/developer/apps/{app_id}/releases", draft);
    route.post("/developer/apps/{app_id}/releases/{release_id}/publish", publish);
    route.get("/developer/branches", branches);
    route.post("/developer/branches", create_branch);
    route.get("/developer/sandboxes", sandboxes);
    route.post("/developer/sandboxes", create_sandbox);
    route.get("/developer/installations", installations);
    route.delete("/developer/installations/{installation_id}", uninstall);
}

#[laravel::input]
#[validate(authenticated)]
struct Name {
    #[validate(required, max_length(120))]
    name: String,
}

#[laravel::input]
#[validate(authenticated)]
struct Registration {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, one_of(["private", "public"]))]
    visibility: String,
    #[validate(required, one_of(["service", "agent"]))]
    kind: String,
}

#[laravel::query]
struct Cursor {
    before: Option<i64>,
}

async fn enroll(user: Authenticated<User>, session: Session) -> laravel::Result<Json<DeveloperAccount>> {
    let org = manager(&user, &session).await?;
    Ok(Json(registry::enroll(org, user.id).await?))
}

async fn register(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<Registration>,
) -> laravel::Result<Json<DeveloperApp>> {
    let org = manager(&user, &session).await?;
    Ok(Json(
        registry::register(org, user.id, &input.name, &input.visibility, &input.kind).await?,
    ))
}

async fn draft(
    user: Authenticated<User>,
    session: Session,
    Params(app_id): Params<i64>,
    Valid(input): Valid<registry::ReleaseTerms>,
) -> laravel::Result<Json<AppRelease>> {
    let org = manager(&user, &session).await?;
    Ok(Json(registry::draft(org, user.id, app_id, &input).await?))
}

async fn publish(
    user: Authenticated<User>,
    session: Session,
    Params((app_id, release_id)): Params<(i64, i64)>,
) -> laravel::Result<Json<AppRelease>> {
    let org = manager(&user, &session).await?;
    Ok(Json(registry::publish(org, user.id, app_id, release_id).await?))
}

async fn create_branch(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<Name>,
) -> laravel::Result<Json<AppBranch>> {
    let org = manager(&user, &session).await?;
    Ok(Json(registry::create_branch(org, user.id, &input.name).await?))
}

async fn create_sandbox(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<Name>,
) -> laravel::Result<Json<AppSandbox>> {
    let org = manager(&user, &session).await?;
    Ok(Json(registry::create_sandbox(org, user.id, &input.name).await?))
}

async fn uninstall(
    user: Authenticated<User>,
    session: Session,
    Params(installation_id): Params<i64>,
) -> laravel::Result<Json<AppInstallation>> {
    let org = manager(&user, &session).await?;
    Ok(Json(registry::uninstall(org, user.id, installation_id).await?))
}

async fn apps(
    user: Authenticated<User>,
    session: Session,
    Query(cursor): Query<Cursor>,
) -> laravel::Result<Json<Vec<DeveloperApp>>> {
    let org = manager(&user, &session).await?;
    registry::require_author(org, user.id).await?;
    Ok(Json(
        DeveloperApp::query()
            .filter(DeveloperApp::developer_org_id.eq(org))
            .when_some(cursor.before, |q, id| q.filter(DeveloperApp::id.lt(id)))
            .order_by(DeveloperApp::id.desc())
            .limit(100)
            .get()
            .await?,
    ))
}

async fn releases(
    user: Authenticated<User>,
    session: Session,
    Params(app_id): Params<i64>,
    Query(cursor): Query<Cursor>,
) -> laravel::Result<Json<Vec<AppRelease>>> {
    let org = manager(&user, &session).await?;
    registry::require_author(org, user.id).await?;
    DeveloperApp::query()
        .filter(DeveloperApp::id.eq(app_id) & DeveloperApp::developer_org_id.eq(org))
        .first_or_fail()
        .await?;
    Ok(Json(
        AppRelease::query()
            .filter(AppRelease::app_id.eq(app_id))
            .when_some(cursor.before, |q, id| q.filter(AppRelease::id.lt(id)))
            .order_by(AppRelease::id.desc())
            .limit(100)
            .get()
            .await?,
    ))
}

async fn branches(
    user: Authenticated<User>,
    session: Session,
    Query(cursor): Query<Cursor>,
) -> laravel::Result<Json<Vec<AppBranch>>> {
    let org = manager(&user, &session).await?;
    Ok(Json(
        AppBranch::query()
            .filter(AppBranch::organization_id.eq(org))
            .when_some(cursor.before, |q, id| q.filter(AppBranch::id.lt(id)))
            .order_by(AppBranch::id.desc())
            .limit(100)
            .get()
            .await?,
    ))
}

async fn sandboxes(
    user: Authenticated<User>,
    session: Session,
    Query(cursor): Query<Cursor>,
) -> laravel::Result<Json<Vec<AppSandbox>>> {
    let org = manager(&user, &session).await?;
    registry::require_author(org, user.id).await?;
    Ok(Json(
        AppSandbox::query()
            .filter(AppSandbox::developer_org_id.eq(org))
            .when_some(cursor.before, |q, id| q.filter(AppSandbox::id.lt(id)))
            .order_by(AppSandbox::id.desc())
            .limit(100)
            .get()
            .await?,
    ))
}

async fn installations(
    user: Authenticated<User>,
    session: Session,
    Query(cursor): Query<Cursor>,
) -> laravel::Result<Json<Vec<AppInstallation>>> {
    let org = manager(&user, &session).await?;
    Ok(Json(
        AppInstallation::query()
            .filter(AppInstallation::organization_id.eq(org))
            .when_some(cursor.before, |q, id| q.filter(AppInstallation::id.lt(id)))
            .order_by(AppInstallation::id.desc())
            .limit(100)
            .get()
            .await?,
    ))
}
