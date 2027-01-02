//! Public release review, app suspension and paid installation authorization.

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::audit;
use crate::models::app_market::AppMarketEntitlement;
use crate::models::developer::{AppClient, AppInstallation, AppRelease, DeveloperApp};
use crate::models::{Organization, OrganizationMembership, User};
use crate::support::authorization::{Permission, Role};

/// Call only after the grant resolver verifies the active installation and release.
pub async fn entitled(installation: &AppInstallation, release: &AppRelease) -> laravel::Result<bool> {
    if installation.release_id != release.id || installation.app_id != release.app_id || release.price_minor < 0 {
        return Ok(false);
    }
    if release.price_minor == 0 {
        return Ok(true);
    }
    let Some(client) = AppClient::first_where(
        AppClient::id.eq(installation.app_client_id) & AppClient::app_id.eq(installation.app_id),
    )
    .await?
    else {
        return Ok(false);
    };
    match client.environment.as_str() {
        "development" => Ok(true),
        "production" => match existing_approval(installation, release).await? {
            Some(approval) => crate::support::developer::host().settled(approval).await,
            None => Ok(false),
        },
        _ => Ok(false),
    }
}

async fn existing_approval(
    installation: &AppInstallation,
    release: &AppRelease,
) -> laravel::Result<Option<AppMarketEntitlement>> {
    AppMarketEntitlement::first_where(
        AppMarketEntitlement::installation_id.eq(installation.id)
            & AppMarketEntitlement::generation.eq(installation.generation)
            & AppMarketEntitlement::organization_id.eq(installation.organization_id)
            & AppMarketEntitlement::branch_id.eq(installation.branch_id)
            & AppMarketEntitlement::release_id.eq(release.id)
            & AppMarketEntitlement::price_minor.eq(release.price_minor)
            & AppMarketEntitlement::currency.eq(release.currency.clone()),
    )
    .await
}

pub(crate) async fn submit(user: &User, session: &Session, release_id: i64) -> laravel::Result<()> {
    db::transaction(async |tx| {
        let org_id = super::manager(user, session).await?;
        let (app, mut release) = lock_public_release(release_id).await?;
        if app.developer_org_id != org_id {
            laravel::abort!(404);
        }
        super::registry::require_author(org_id, user.id).await?;
        if release.status != "draft" || app.status != "active" {
            laravel::abort!(409, "Submission requires a draft release and an active app.");
        }
        let user_id = user.id;
        db::query!(
            tx,
            "INSERT INTO app_market_submissions (release_id, submitted_by, created_at, updated_at)
            VALUES ({release_id}, {user_id}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .insert()
        .await?;
        update!(release { status: "submitted" }).await?;
        audit::record(
            Some(user.id),
            Some(org_id),
            "app_release.submitted",
            "app_release",
            Some(release_id),
        )
        .await
    })
    .await
}

async fn lock_public_release(release_id: i64) -> laravel::Result<(DeveloperApp, AppRelease)> {
    let release = AppRelease::find(release_id).await?.or_abort(404)?;
    let app = DeveloperApp::query()
        .filter(DeveloperApp::id.eq(release.app_id) & DeveloperApp::visibility.eq("public"))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)?;
    let release = AppRelease::query()
        .filter(AppRelease::id.eq(release_id) & AppRelease::app_id.eq(app.id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)?;
    Ok((app, release))
}

fn require_admin(user: &User) -> laravel::Result<()> {
    if !user.is_platform_admin || user.deletion_requested_at.is_some() || user.email_verified_at.is_none() {
        laravel::abort!(404);
    }
    Ok(())
}

async fn independent_admin(user: &User, org_id: i64) -> laravel::Result<()> {
    require_admin(user)?;
    let actor = user.id;
    db::query!(
        "SELECT id FROM organizations WHERE id = {org_id} AND deletion_requested_at IS NULL AND owner_id <> {actor}
        AND NOT EXISTS (SELECT 1 FROM organization_memberships WHERE organization_id = {org_id} AND user_id = {actor})
        AND NOT EXISTS (SELECT 1 FROM developer_accounts WHERE organization_id = {org_id} AND user_id = {actor})"
    )
    .select_one()
    .await?
    .or_abort(404)?;
    Ok(())
}

pub(crate) async fn review(user: &User, release_id: i64, decision: &str) -> laravel::Result<&'static str> {
    require_admin(user)?;
    let (status, action) = match decision {
        "approve" => ("approved", "app_release.approved"),
        "reject" => ("rejected", "app_release.rejected"),
        _ => laravel::abort!(422, "Unknown review decision."),
    };
    db::transaction(async |_| {
        let (app, mut release) = lock_public_release(release_id).await?;
        independent_admin(user, app.developer_org_id).await?;
        if release.status != "submitted" || app.status != "active" {
            laravel::abort!(409, "Review requires a submitted release and an active app.");
        }
        let actor = user.id;
        db::query!("SELECT id FROM app_market_submissions WHERE release_id = {release_id} AND submitted_by <> {actor}")
            .select_one()
            .await?
            .or_abort(404)?;
        update!(release { status }).await?;
        audit::record(
            Some(actor),
            Some(app.developer_org_id),
            action,
            "app_release",
            Some(release_id),
        )
        .await?;
        Ok(status)
    })
    .await
}

pub(crate) async fn suspension(user: &User, app_id: i64, status: &str) -> laravel::Result<()> {
    require_admin(user)?;
    let action = match status {
        "active" => "developer_app.reinstated",
        "suspended" => "developer_app.suspended",
        _ => laravel::abort!(422, "Unknown app status."),
    };
    db::transaction(async |tx| {
        let mut app = DeveloperApp::query().filter(DeveloperApp::id.eq(app_id)).lock_for_update().first().await?.or_abort(404)?;
        independent_admin(user, app.developer_org_id).await?;
        if app.status == status {
            return Ok(());
        }
        update!(app { status }).await?;
        if status == "suspended" {
            db::query!(tx, "UPDATE app_clients SET generation = generation + 1, secret_hash = '', updated_at = CURRENT_TIMESTAMP
                WHERE app_id = {app_id}").update().await?;
            db::query!(tx, "UPDATE app_installations SET generation = generation + 1, status = 'uninstalled', scopes = '', updated_at = CURRENT_TIMESTAMP
                WHERE app_id = {app_id} AND status = 'active'").update().await?;
        }
        audit::record(Some(user.id), Some(app.developer_org_id), action, "developer_app", Some(app_id)).await
    }).await
}

#[derive(db::FromRow, Serialize)]
pub(crate) struct Listing {
    app_id: i64,
    name: String,
    release_id: i64,
    version: i64,
    description: String,
    scopes: String,
    api_version: String,
    price_minor: i64,
    currency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    client_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    install_url: Option<String>,
}

fn page(mut rows: Vec<Listing>, key: fn(&Listing) -> i64) -> (Vec<Listing>, Option<i64>) {
    let more = rows.len() > 50;
    rows.truncate(50);
    let next = if more { rows.last().map(key) } else { None };
    (rows, next)
}

pub(crate) async fn marketplace(after: i64, search: &str) -> laravel::Result<(Vec<Listing>, Option<i64>)> {
    let mut rows = db::query!("SELECT a.id AS app_id, a.name, r.id AS release_id, r.version, r.description, r.scopes,
            r.api_version, r.price_minor, r.currency, c.client_id, c.redirect_uri AS install_url
        FROM developer_apps a JOIN app_clients c ON c.app_id = a.id AND c.environment = 'production' AND c.secret_hash <> ''
        JOIN app_releases r ON r.app_id = a.id AND r.status = 'released'
        JOIN organizations o ON o.id = a.developer_org_id AND o.deletion_requested_at IS NULL
        JOIN users publisher ON publisher.id = o.owner_id AND publisher.deletion_requested_at IS NULL
        WHERE a.visibility = 'public' AND a.status = 'active' AND a.id > {after}
        AND (strpos(lower(a.name), lower({search})) > 0 OR strpos(lower(r.description), lower({search})) > 0)
        AND r.version = (SELECT MAX(v.version) FROM app_releases v WHERE v.app_id = a.id AND v.status = 'released')
        ORDER BY a.id LIMIT 51").select_as::<Listing>().await?;
    for row in &mut rows {
        // Never serialize the callback, its path, query or credentials.
        row.install_url = row.install_url.take().and_then(|callback| {
            let url = laravel::http::client::reqwest::Url::parse(&callback).ok()?;
            if url.scheme() != "https"
                || url.host_str().is_none()
                || !url.username().is_empty()
                || url.password().is_some()
            {
                return None;
            }
            Some(format!("{}/install", url.origin().ascii_serialization()))
        });
    }
    Ok(page(rows, |row| row.app_id))
}

pub(crate) async fn reviews(user: &User, after: i64) -> laravel::Result<(Vec<Listing>, Option<i64>)> {
    require_admin(user)?;
    let actor = user.id;
    let rows = db::query!(
        "SELECT a.id AS app_id, a.name, r.id AS release_id, r.version, r.description, r.scopes,
            r.api_version, r.price_minor, r.currency, CAST(NULL AS TEXT) AS client_id, CAST(NULL AS TEXT) AS install_url
        FROM app_releases r JOIN developer_apps a ON a.id = r.app_id
        JOIN organizations o ON o.id = a.developer_org_id AND o.owner_id <> {actor} AND o.deletion_requested_at IS NULL
        JOIN app_market_submissions s ON s.release_id = r.id AND s.submitted_by <> {actor}
        WHERE r.status = 'submitted' AND r.id > {after} AND a.status = 'active' AND a.visibility = 'public'
        AND NOT EXISTS (SELECT 1 FROM organization_memberships m WHERE m.organization_id = o.id AND m.user_id = {actor})
        AND NOT EXISTS (SELECT 1 FROM developer_accounts d WHERE d.organization_id = o.id AND d.user_id = {actor})
        ORDER BY r.id LIMIT 51"
    )
    .select_as::<Listing>()
    .await?;
    Ok(page(rows, |row| row.release_id))
}

/// Terms displayed to the billing manager. All values must match the locked installation.
#[laravel::input]
#[validate(authenticated)]
pub(crate) struct BillingQuote {
    #[validate(min_value(1))]
    pub release_id: i64,
    #[validate(min_value(1))]
    pub generation: i64,
    #[validate(min_value(1))]
    pub price_minor: i64,
    #[validate(required, min_length(3), max_length(3))]
    pub currency: String,
}

pub(crate) async fn approve_billing(
    user: &User,
    org_id: i64,
    installation_id: i64,
    quote: &BillingQuote,
) -> laravel::Result<AppMarketEntitlement> {
    db::transaction(async |_| {
        let membership = OrganizationMembership::query()
            .filter(OrganizationMembership::user_id.eq(user.id) & OrganizationMembership::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        if !Role::parse(&membership.role).is_some_and(|role| role.grants(Permission::BillingManage))
            || user.deletion_requested_at.is_some()
            || user.email_verified_at.is_none()
        {
            laravel::abort!(403);
        }
        Organization::first_where(Organization::id.eq(org_id) & Organization::deletion_requested_at.is_null())
            .await?
            .or_abort(404)?;
        let installation = AppInstallation::query()
            .filter(AppInstallation::id.eq(installation_id) & AppInstallation::organization_id.eq(org_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        let app = DeveloperApp::first_where(
            DeveloperApp::id.eq(installation.app_id)
                & DeveloperApp::status.eq("active")
                & DeveloperApp::visibility.eq("public"),
        )
        .await?
        .or_abort(404)?;
        let client = AppClient::first_where(
            AppClient::id.eq(installation.app_client_id)
                & AppClient::app_id.eq(app.id)
                & AppClient::environment.eq("production"),
        )
        .await?
        .or_abort(409)?;
        let release =
            AppRelease::first_where(AppRelease::id.eq(installation.release_id) & AppRelease::app_id.eq(app.id))
                .await?
                .or_abort(404)?;
        super::registry::eligible(org_id, &client, &release, installation.branch_id).await?;
        if installation.status != "active"
            || client.secret_hash.is_empty()
            || release.status != "released"
            || quote.generation != installation.generation
            || quote.release_id != release.id
            || quote.price_minor != release.price_minor
            || quote.currency != release.currency
        {
            laravel::abort!(409, "Installation or price has changed.");
        }
        if let Some(approval) = existing_approval(&installation, &release).await? {
            return Ok(approval);
        }
        let (platform_minor, developer_minor) = crate::support::developer::host()
            .allocation(release.price_minor)
            .or_abort(422)?;
        let approval = create!(AppMarketEntitlement {
            installation_id,
            release_id: release.id,
            generation: installation.generation,
            organization_id: org_id,
            developer_org_id: app.developer_org_id,
            branch_id: installation.branch_id,
            approved_by: user.id,
            price_minor: release.price_minor,
            currency: release.currency.clone(),
            platform_minor,
            developer_minor,
        })
        .await?;
        audit::record(
            Some(user.id),
            Some(org_id),
            "app_billing.approved",
            "app_market_entitlement",
            Some(approval.id),
        )
        .await?;
        Ok(approval)
    })
    .await
}

/// Bind the decision to the exact listing and installation shown in the dashboard.
#[laravel::input]
#[validate(authenticated)]
pub(crate) struct InstallQuote {
    pub organization_id: i64,
    pub branch_id: i64,
    pub release_id: i64,
    pub generation: i64,
    pub client_id: String,
    pub name: String,
    pub scopes: String,
    pub price_minor: i64,
    pub currency: String,
    pub api_version: String,
    pub version: i64,
    pub decision: String,
}

pub(crate) async fn install_listing(
    user: &User,
    session: &Session,
    quote: InstallQuote,
) -> laravel::Result<AppInstallation> {
    db::transaction_with_attempts(3, async |_| {
        let org = super::manager(user, session).await?;
        if quote.organization_id != org || quote.decision != "approve" || quote.generation < 0 {
            laravel::abort!(403);
        }
        let target =
            AppClient::first_where(AppClient::client_id.eq(&quote.client_id) & AppClient::environment.eq("production"))
                .await?
                .or_abort(404)?;
        // Serialize with publication before choosing the highest reviewed, published version.
        let app = DeveloperApp::query()
            .filter(
                DeveloperApp::id.eq(target.app_id)
                    & DeveloperApp::visibility.eq("public")
                    & DeveloperApp::status.eq("active"),
            )
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        let client = AppClient::query()
            .filter(
                AppClient::id.eq(target.id)
                    & AppClient::app_id.eq(app.id)
                    & AppClient::client_id.eq(&quote.client_id)
                    & AppClient::environment.eq("production"),
            )
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        if client.secret_hash.is_empty() {
            laravel::abort!(404);
        }
        let release = AppRelease::query()
            .filter(AppRelease::app_id.eq(app.id) & AppRelease::status.eq("released"))
            .order_by(AppRelease::version.desc())
            .first()
            .await?
            .or_abort(404)?;
        if app.name != quote.name
            || release.id != quote.release_id
            || release.version != quote.version
            || release.scopes != quote.scopes
            || release.price_minor != quote.price_minor
            || release.currency != quote.currency
            || release.api_version != quote.api_version
        {
            laravel::abort!(409, "Review the current marketplace listing.");
        }
        let current = super::registry::consent_generation(org, &client, &release, quote.branch_id).await?;
        if current != quote.generation {
            laravel::abort!(409, "Review the current installation.");
        }
        let installed =
            super::registry::install(org, user.id, &client, &release, quote.branch_id, &release.scopes).await?;
        if Some(installed.generation) != current.checked_add(1) {
            laravel::abort!(409);
        }
        Ok(installed)
    })
    .await
}
