//! Registry writes and the installation policy shared with the OAuth consent flow.

use laravel::model::{create, update};
use laravel::{OrAbort, db};

use crate::actions::audit;
use crate::models::developer::*;
use crate::models::organization::roles;
use crate::models::{Organization, OrganizationMembership, User};
use crate::support::authorization::{Permission, Role};
use crate::support::developer::{supports_version, valid_scopes};

/// Recheck the manager under lock and serialize mutations of this tenant's registry.
pub(super) async fn lock_manager(organization_id: i64, user_id: i64) -> laravel::Result<()> {
    User::query()
        .filter(User::id.eq(user_id) & User::deletion_requested_at.is_null() & User::email_verified_at.is_not_null())
        .shared_lock()
        .first()
        .await?
        .or_abort(404)?;
    Organization::query()
        .filter(Organization::id.eq(organization_id) & Organization::deletion_requested_at.is_null())
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)?;
    let membership = OrganizationMembership::query()
        .filter(
            OrganizationMembership::organization_id.eq(organization_id) & OrganizationMembership::user_id.eq(user_id),
        )
        .shared_lock()
        .first()
        .await?
        .or_abort(404)?;
    if !Role::parse(&membership.role).is_some_and(|role| role.grants(Permission::ApiManage)) {
        laravel::abort!(403, "Your role cannot manage applications.");
    }
    Ok(())
}

pub(crate) async fn require_author(organization_id: i64, user_id: i64) -> laravel::Result<()> {
    if !DeveloperAccount::query()
        .filter(DeveloperAccount::organization_id.eq(organization_id) & DeveloperAccount::user_id.eq(user_id))
        .exists()
        .await?
    {
        laravel::abort!(403, "Enroll as a developer in this organization first.");
    }
    Ok(())
}

async fn lock_author(organization_id: i64, user_id: i64) -> laravel::Result<()> {
    lock_manager(organization_id, user_id).await?;
    require_author(organization_id, user_id).await
}

pub(crate) async fn enroll(organization_id: i64, user_id: i64) -> laravel::Result<DeveloperAccount> {
    db::transaction(async |_| {
        lock_manager(organization_id, user_id).await?;
        if let Some(account) = DeveloperAccount::first_where(
            DeveloperAccount::organization_id.eq(organization_id) & DeveloperAccount::user_id.eq(user_id),
        )
        .await?
        {
            return Ok(account);
        }
        let account = create!(DeveloperAccount {
            user_id,
            organization_id
        })
        .await?;
        audit::record(
            Some(user_id),
            Some(organization_id),
            "developer.enrolled",
            "developer_account",
            Some(account.id),
        )
        .await?;
        Ok(account)
    })
    .await
}

fn check_name(name: &str) -> laravel::Result<()> {
    if name.trim().is_empty() || name.chars().count() > 120 || name.chars().any(char::is_control) {
        laravel::abort!(422, "Use a display name of 1 to 120 printable characters.");
    }
    Ok(())
}

pub(crate) async fn register(
    organization_id: i64,
    user_id: i64,
    name: &str,
    visibility: &str,
    kind: &str,
) -> laravel::Result<DeveloperApp> {
    check_name(name)?;
    db::transaction(async |_| {
        lock_author(organization_id, user_id).await?;
        let app = create!(DeveloperApp {
            developer_org_id: organization_id,
            name,
            visibility,
            kind,
            status: "active",
        })
        .await?;
        audit::record(
            Some(user_id),
            Some(organization_id),
            "developer.app_registered",
            "developer_app",
            Some(app.id),
        )
        .await?;
        Ok(app)
    })
    .await
}

pub(crate) async fn create_branch(organization_id: i64, user_id: i64, name: &str) -> laravel::Result<AppBranch> {
    check_name(name)?;
    db::transaction(async |_| {
        lock_manager(organization_id, user_id).await?;
        if AppBranch::query()
            .filter(AppBranch::organization_id.eq(organization_id) & AppBranch::name.eq(name))
            .exists()
            .await?
        {
            laravel::abort!(409, "This organization already has a branch with that name.");
        }
        let branch = create!(AppBranch { organization_id, name }).await?;
        audit::record(
            Some(user_id),
            Some(organization_id),
            "developer.branch_created",
            "app_branch",
            Some(branch.id),
        )
        .await?;
        Ok(branch)
    })
    .await
}

pub(crate) async fn create_sandbox(developer_org_id: i64, user_id: i64, name: &str) -> laravel::Result<AppSandbox> {
    check_name(name)?;
    db::transaction(async |_| {
        lock_author(developer_org_id, user_id).await?;
        let tenant = create!(Organization {
            owner_id: user_id,
            name,
            slug: format!("sandbox-{}", laravel::str::random(24).to_ascii_lowercase()),
        })
        .await?;
        create!(OrganizationMembership {
            organization_id: tenant.id,
            user_id,
            role: roles::OWNER
        })
        .await?;
        let sandbox = create!(AppSandbox {
            organization_id: tenant.id,
            developer_org_id
        })
        .await?;
        audit::record(
            Some(user_id),
            Some(developer_org_id),
            "developer.sandbox_created",
            "app_sandbox",
            Some(sandbox.id),
        )
        .await?;
        audit::record(
            Some(user_id),
            Some(tenant.id),
            "organization.created",
            "organization",
            Some(tenant.id),
        )
        .await?;
        Ok(sandbox)
    })
    .await
}

async fn lock_owned_app(organization_id: i64, app_id: i64) -> laravel::Result<DeveloperApp> {
    let app = DeveloperApp::query()
        .filter(DeveloperApp::id.eq(app_id) & DeveloperApp::developer_org_id.eq(organization_id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)?;
    if app.status != "active" {
        laravel::abort!(409, "The application must be active.");
    }
    Ok(app)
}

fn canonical_scopes(input: &str) -> laravel::Result<String> {
    if input.len() > 1024 {
        laravel::abort!(422, "Scope list is too long.");
    }
    let mut names: Vec<_> = input.split_ascii_whitespace().collect();
    names.sort_unstable();
    names.dedup();
    let scopes = names.join(" ");
    if scopes.is_empty() || !valid_scopes(&scopes) {
        laravel::abort!(422, "Select registered scopes.");
    }
    Ok(scopes)
}

/// Immutable release terms supplied by a developer.
#[laravel::input]
#[validate(authenticated)]
pub(crate) struct ReleaseTerms {
    #[validate(required, min_value(1))]
    pub(crate) version: i64,
    #[validate(required, max_length(32))]
    pub(crate) api_version: String,
    #[validate(required, max_length(1024))]
    pub(crate) scopes: String,
    #[validate(required, max_length(1024))]
    pub(crate) description: String,
    #[validate(required, min_value(0))]
    pub(crate) price_minor: i64,
    #[validate(required, max_length(3))]
    pub(crate) currency: String,
}

pub(crate) async fn draft(
    organization_id: i64,
    user_id: i64,
    app_id: i64,
    terms: &ReleaseTerms,
) -> laravel::Result<AppRelease> {
    // The dashboard and SDK must display and approve the exact integers stored by Postgres.
    const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;
    if terms.price_minor > MAX_SAFE_INTEGER || terms.version > MAX_SAFE_INTEGER {
        laravel::abort!(422, "Release version or price exceeds the supported integer range.");
    }
    if terms
        .description
        .chars()
        .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\r' | '\t'))
    {
        laravel::abort!(422, "The description contains an invalid control character.");
    }
    let scopes = canonical_scopes(&terms.scopes)?;
    if !supports_version(&terms.api_version) {
        laravel::abort!(422, "Unsupported API version.");
    }
    if terms.currency.len() != 3 || !terms.currency.bytes().all(|c| c.is_ascii_uppercase()) {
        laravel::abort!(422, "Use an uppercase three-letter currency code.");
    }
    db::transaction(async |_| {
        lock_author(organization_id, user_id).await?;
        let app = lock_owned_app(organization_id, app_id).await?;
        if terms.price_minor > 0 && app.visibility != "public" {
            laravel::abort!(422, "Only public apps can specify a price.");
        }
        if AppRelease::query()
            .filter(AppRelease::app_id.eq(app.id) & AppRelease::version.eq(terms.version))
            .exists()
            .await?
        {
            laravel::abort!(409, "This application version already exists.");
        }
        let release = create!(AppRelease {
            app_id,
            version: terms.version,
            api_version: &terms.api_version,
            scopes: &scopes,
            description: &terms.description,
            price_minor: terms.price_minor,
            currency: &terms.currency,
            status: "draft",
        })
        .await?;
        audit::record(
            Some(user_id),
            Some(organization_id),
            "developer.release_created",
            "app_release",
            Some(release.id),
        )
        .await?;
        Ok(release)
    })
    .await
}

pub(crate) async fn publish(
    organization_id: i64,
    user_id: i64,
    app_id: i64,
    release_id: i64,
) -> laravel::Result<AppRelease> {
    db::transaction(async |_| {
        lock_author(organization_id, user_id).await?;
        let app = lock_owned_app(organization_id, app_id).await?;
        let mut release = AppRelease::query()
            .filter(AppRelease::id.eq(release_id) & AppRelease::app_id.eq(app_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        if !matches!(
            (app.visibility.as_str(), release.status.as_str()),
            ("private", "draft") | ("public", "approved")
        ) {
            laravel::abort!(409, "This release is ineligible for publication.");
        }
        update!(release { status: "released" }).await?;
        audit::record(
            Some(user_id),
            Some(organization_id),
            "developer.release_published",
            "app_release",
            Some(release.id),
        )
        .await?;
        Ok(release)
    })
    .await
}

/// Read-only preflight for a manager viewing a consent screen.
pub async fn eligible(
    organization_id: i64,
    client: &AppClient,
    release: &AppRelease,
    branch_id: i64,
) -> laravel::Result<()> {
    consent_generation(organization_id, client, release, branch_id).await?;
    Ok(())
}

/// Captures the authorized target and its generation in one read-only preflight for OAuth.
pub async fn consent_generation(
    organization_id: i64,
    client: &AppClient,
    release: &AppRelease,
    branch_id: i64,
) -> laravel::Result<i64> {
    Organization::query()
        .filter(Organization::id.eq(organization_id) & Organization::deletion_requested_at.is_null())
        .first()
        .await?
        .or_abort(404)?;
    let existing = check_target(organization_id, client, release, branch_id, false).await?;
    Ok(existing.map_or(0, |installation| installation.generation))
}

/// Re-read the resources bound to consent. At decision time, lock them until OAuth commits.
async fn check_target(
    organization_id: i64,
    client: &AppClient,
    release: &AppRelease,
    branch_id: i64,
    lock: bool,
) -> laravel::Result<Option<AppInstallation>> {
    AppBranch::query()
        .filter(AppBranch::id.eq(branch_id) & AppBranch::organization_id.eq(organization_id))
        .when(lock, |query| query.shared_lock())
        .first()
        .await?
        .or_abort(404)?;
    let app = DeveloperApp::query()
        .filter(DeveloperApp::id.eq(client.app_id) & DeveloperApp::status.eq("active"))
        .when(lock, |query| query.shared_lock())
        .first()
        .await?
        .or_abort(404)?;
    let publisher = Organization::query()
        .filter(Organization::id.eq(app.developer_org_id) & Organization::deletion_requested_at.is_null())
        .first()
        .await?
        .or_abort(404)?;
    if crate::actions::account_deletion::closes_with_owner(&publisher).await? {
        laravel::abort!(404);
    }
    let live_client = AppClient::query()
        .filter(AppClient::id.eq(client.id) & AppClient::app_id.eq(app.id))
        .when(lock, |query| query.shared_lock())
        .first()
        .await?
        .or_abort(404)?;
    let live_release = AppRelease::query()
        .filter(AppRelease::id.eq(release.id) & AppRelease::app_id.eq(app.id))
        .when(lock, |query| query.shared_lock())
        .first()
        .await?
        .or_abort(404)?;
    let sandbox = AppSandbox::first_where(AppSandbox::organization_id.eq(organization_id)).await?;
    if !distribution::permits(
        &live_client.environment,
        &app.visibility,
        &live_release.status,
        app.developer_org_id,
        organization_id,
        sandbox.map(|s| s.developer_org_id),
    ) {
        laravel::abort!(404);
    }
    if !supports_version(&live_release.api_version) {
        laravel::abort!(409, "Select a release with a supported API version.");
    }
    if live_client.generation != client.generation
        || live_client.environment != client.environment
        || live_client.redirect_uri != client.redirect_uri
        || live_client.client_id != client.client_id
        || live_release.app_id != release.app_id
        || live_release.version != release.version
        || live_release.api_version != release.api_version
        || live_release.scopes != release.scopes
        || live_release.price_minor != release.price_minor
        || live_release.currency != release.currency
    {
        laravel::abort!(409, "The application changed. Start a new authorization.");
    }
    let current = AppInstallation::query()
        .filter(
            AppInstallation::app_client_id.eq(client.id)
                & AppInstallation::organization_id.eq(organization_id)
                & AppInstallation::branch_id.eq(branch_id),
        )
        .when(lock, |query| query.lock_for_update())
        .first()
        .await?;
    if let Some(current) = &current {
        let previous = AppRelease::query()
            .filter(AppRelease::id.eq(current.release_id) & AppRelease::app_id.eq(app.id))
            .first()
            .await?
            .or_abort(404)?;
        if current.app_id != app.id || live_release.version < previous.version {
            laravel::abort!(409, "Cannot replace an installation with an earlier version.");
        }
    }
    Ok(current)
}

/// Called inside OAuth's transaction after it consumes the one-time consent decision.
/// A successful consent replaces all prior permissions, including on a same-version reauthorization.
pub async fn install(
    organization_id: i64,
    user_id: i64,
    client: &AppClient,
    release: &AppRelease,
    branch_id: i64,
    scopes: &str,
) -> laravel::Result<AppInstallation> {
    lock_manager(organization_id, user_id).await?;
    let current = check_target(organization_id, client, release, branch_id, true).await?;
    let scopes = canonical_scopes(scopes)?;
    if !scopes
        .split(' ')
        .all(|s| release.scopes.split(' ').any(|declared| declared == s))
    {
        laravel::abort!(422, "Requested scopes exceed the release declaration.");
    }
    let (installation, action) = match current {
        Some(mut installation) => {
            let generation = next_generation(installation.generation)?;
            update!(installation {
                release_id: release.id,
                approved_by: user_id,
                scopes: &scopes,
                generation,
                status: "active"
            })
            .await?;
            (installation, "developer.installation_reauthorized")
        }
        None => {
            let installation = create!(AppInstallation {
                app_id: client.app_id,
                app_client_id: client.id,
                release_id: release.id,
                organization_id,
                branch_id,
                approved_by: user_id,
                scopes: &scopes,
                generation: 1_i64,
                status: "active",
            })
            .await?;
            (installation, "developer.installed")
        }
    };
    audit::record(
        Some(user_id),
        Some(organization_id),
        action,
        "app_installation",
        Some(installation.id),
    )
    .await?;
    Ok(installation)
}

fn next_generation(current: i64) -> laravel::Result<i64> {
    match current.checked_add(1) {
        Some(value) => Ok(value),
        None => laravel::abort!(409, "Installation generation exhausted."),
    }
}

pub(crate) async fn uninstall(
    organization_id: i64,
    user_id: i64,
    installation_id: i64,
) -> laravel::Result<AppInstallation> {
    db::transaction(async |_| {
        lock_manager(organization_id, user_id).await?;
        let mut installation = AppInstallation::query()
            .filter(AppInstallation::id.eq(installation_id) & AppInstallation::organization_id.eq(organization_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        if installation.status != "uninstalled" {
            let generation = next_generation(installation.generation)?;
            update!(installation {
                status: "uninstalled",
                scopes: "",
                generation
            })
            .await?;
            audit::record(
                Some(user_id),
                Some(organization_id),
                "developer.uninstalled",
                "app_installation",
                Some(installation.id),
            )
            .await?;
        }
        Ok(installation)
    })
    .await
}

// Kept independent of storage so the complete distribution matrix can be verified directly.
mod distribution {
    pub(super) fn permits(
        environment: &str,
        visibility: &str,
        status: &str,
        developer_org_id: i64,
        installing_org_id: i64,
        sandbox_sponsor: Option<i64>,
    ) -> bool {
        match (environment, visibility, status, sandbox_sponsor) {
            ("development", "private" | "public", "draft" | "released", Some(sponsor)) => sponsor == developer_org_id,
            ("production", "private", "released", None) => developer_org_id == installing_org_id,
            ("production", "public", "released", None) => true,
            _ => false,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::permits;

        #[test]
        fn check_all_distribution_combinations() {
            for environment in ["development", "production", "other"] {
                for visibility in ["private", "public", "other"] {
                    for status in ["draft", "submitted", "approved", "rejected", "released", "other"] {
                        for (tenant, sponsor) in [(1, None), (2, None), (3, Some(1)), (4, Some(2))] {
                            let expected = match tenant {
                                1 => {
                                    environment == "production"
                                        && ["private", "public"].contains(&visibility)
                                        && status == "released"
                                }
                                2 => environment == "production" && visibility == "public" && status == "released",
                                3 => {
                                    environment == "development"
                                        && ["private", "public"].contains(&visibility)
                                        && ["draft", "released"].contains(&status)
                                }
                                _ => false,
                            };
                            assert_eq!(
                                permits(environment, visibility, status, 1, tenant, sponsor),
                                expected,
                                "environment={environment}, visibility={visibility}, status={status}, tenant={tenant}"
                            );
                        }
                    }
                }
            }
        }
    }
}
