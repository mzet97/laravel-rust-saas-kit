//! Installation authorization. Web sessions manage apps, bearer grants invoke their public contract.
use laravel::db;
use laravel::prelude::*;

use crate::config::developer::Developer;
use crate::models::User;
use crate::models::developer::{AppInstallation, AppRelease};
use crate::support::authorization::{Permission, Role};
use crate::support::developer::{Grant, supports_version, valid_scopes};
use crate::support::tenancy::TenantContext;

pub mod events;
pub mod market;
pub mod oauth;
pub mod registry;
pub mod requests;

/// Shared by navigation and the request guard, using the current tenant membership.
pub(crate) fn can_manage(user: &User, context: &TenantContext) -> bool {
    user.deletion_requested_at.is_none()
        && user.email_verified_at.is_some()
        && context.organization.deletion_requested_at.is_none()
        && context.can_permission(Permission::ApiManage)
}

/// Resolve the active tenant and check the verified manager's authority.
pub async fn manager(user: &User, session: &Session) -> laravel::Result<i64> {
    let context = TenantContext::from_session_for_write(user, session).await?;
    if !can_manage(user, &context) {
        laravel::abort!(403, "An active, verified organization manager is required.");
    }
    Ok(context.organization.id)
}

#[derive(db::FromRow)]
struct Authority {
    organization_id: i64,
    branch_id: i64,
    app_id: i64,
    release_id: i64,
    scopes: String,
    declared: String,
    api_version: String,
    kind: String,
    environment: String,
    role: String,
    price_minor: i64,
}

/// Read all mutable authority in one snapshot. Credential validation also checks client generation.
pub async fn grant(installation_id: i64, generation: i64) -> laravel::Result<Option<Grant>> {
    let row: Option<Authority> = db::query!(
        "SELECT i.organization_id,i.branch_id,i.app_id,i.release_id,i.scopes,r.scopes AS declared,
                r.api_version,a.kind,c.environment,m.role,r.price_minor
        FROM app_installations i
        JOIN app_clients c ON c.id=i.app_client_id AND c.app_id=i.app_id
        JOIN app_releases r ON r.id=i.release_id AND r.app_id=i.app_id
        JOIN developer_apps a ON a.id=i.app_id AND a.status='active'
        JOIN app_branches b ON b.id=i.branch_id AND b.organization_id=i.organization_id
        JOIN organizations o ON o.id=i.organization_id AND o.deletion_requested_at IS NULL
        JOIN organizations d ON d.id=a.developer_org_id AND d.deletion_requested_at IS NULL
        JOIN users publisher ON publisher.id=d.owner_id AND publisher.deletion_requested_at IS NULL
        JOIN users tenant ON tenant.id=o.owner_id AND tenant.deletion_requested_at IS NULL
        JOIN users u ON u.id=i.approved_by AND u.deletion_requested_at IS NULL AND u.email_verified_at IS NOT NULL
        JOIN organization_memberships m ON m.organization_id=i.organization_id AND m.user_id=i.approved_by
        LEFT JOIN app_sandboxes s ON s.organization_id=i.organization_id
        WHERE i.id={installation_id} AND i.generation={generation} AND i.status='active'
        AND ((c.environment='production' AND s.id IS NULL AND r.status='released'
              AND (a.visibility='public' OR (a.visibility='private' AND a.developer_org_id=i.organization_id)))
             OR (c.environment='development' AND s.developer_org_id=a.developer_org_id
                 AND r.status IN ('draft','released')))"
    )
    .select_one_as()
    .await?;
    let Some(row) = row else { return Ok(None) };
    if !Role::parse(&row.role).is_some_and(|role| role.grants(Permission::ApiManage))
        || !supports_version(&row.api_version)
        || !valid_scopes(&row.scopes)
        || !row
            .scopes
            .split(' ')
            .all(|scope| row.declared.split(' ').any(|s| s == scope))
        || !matches!(row.kind.as_str(), "agent" | "service")
        || row.price_minor < 0
    {
        return Ok(None);
    }
    if row.price_minor > 0 && row.environment == "production" {
        let Some(install) = AppInstallation::find(installation_id).await? else {
            return Ok(None);
        };
        let Some(release) = AppRelease::find(row.release_id).await? else {
            return Ok(None);
        };
        if install.generation != generation
            || install.status != "active"
            || install.release_id != row.release_id
            || !market::entitled(&install, &release).await?
        {
            return Ok(None);
        }
    }
    Ok(Some(Grant {
        installation_id,
        organization_id: row.organization_id,
        branch_id: row.branch_id,
        app_id: row.app_id,
        generation,
        scopes: row.scopes,
        api_version: row.api_version,
        kind: row.kind,
        environment: row.environment,
    }))
}

/// Authorize a bearer request for this exact target and consume its quota.
pub async fn access(
    request: &Request,
    version: &str,
    organization_id: i64,
    branch_id: i64,
    installation_id: i64,
    scope: &str,
) -> laravel::Result<Grant> {
    let grant = oauth::authenticate(request).await?;
    if (grant.organization_id, grant.branch_id, grant.installation_id) != (organization_id, branch_id, installation_id)
        || grant.api_version != version
        || !supports_version(version)
    {
        laravel::abort!(404);
    }
    if !consume(installation_id, grant.allows(scope)).await? {
        laravel::abort!(429, "Installation request limit reached. Retry next minute.");
    }
    if !grant.allows(scope) {
        laravel::abort!(403, "Insufficient scope.");
    }
    Ok(grant)
}

/// A single bounded row per installation survives process restarts and concurrent cold bursts.
pub async fn consume(installation_id: i64, permitted: bool) -> laravel::Result<bool> {
    let minute = laravel::now().timestamp().as_second().div_euclid(60);
    let limit = laravel::config()
        .section::<Developer>()
        .requests_per_minute
        .clamp(1, 100_000);
    let denied = i64::from(!permitted);
    let requests=db::query!(
        "INSERT INTO app_request_counters AS c
        (installation_id,minute,requests,total,denied,created_at,updated_at)
        VALUES ({installation_id},{minute},1,1,{denied},CURRENT_TIMESTAMP,CURRENT_TIMESTAMP)
        ON CONFLICT (installation_id) DO UPDATE SET
        minute=EXCLUDED.minute, requests=CASE WHEN c.minute=EXCLUDED.minute THEN c.requests+1 ELSE 1 END,
        total=c.total+1, denied=c.denied+CASE WHEN c.minute=EXCLUDED.minute AND c.requests>={limit} THEN 1 ELSE EXCLUDED.denied END,
        updated_at=CURRENT_TIMESTAMP RETURNING requests"
    ).scalar::<i64>().await?.or_abort(500)?;
    Ok(requests <= limit)
}
