//! Project bounded tenant activity and publisher totals without exposing customer identities.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::developer::manager;
use crate::models::developer::*;
use crate::models::{AuditLog, Organization, User};
use crate::support::developer::host;

#[derive(db::FromRow, serde::Serialize)]
struct AppTotals {
    app_id: i64,
    active_installs: i64,
    total: i64,
    denied: i64,
}

#[derive(db::FromRow, serde::Serialize)]
struct InstalledApp {
    installation_id: i64,
    name: String,
    environment: String,
    developer_minor: Option<i64>,
    platform_minor: Option<i64>,
}

#[derive(db::FromRow, serde::Serialize)]
struct Delivery {
    installation_id: i64,
    topic: String,
    status: String,
    attempts: i64,
    response_code: Option<i64>,
    updated_at: laravel::time::Timestamp,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let org = manager(&user, &session).await?;
    let tenant = Organization::find_or_fail(org).await?;
    let organization = json!({"id":org,"name":tenant.name});
    let enrolled = DeveloperAccount::first_where(
        DeveloperAccount::organization_id.eq(org) & DeveloperAccount::user_id.eq(user.id),
    )
    .await?
    .is_some();
    let (apps, clients, releases, sandboxes, publisher_usage) = if enrolled {
        let apps = DeveloperApp::query()
            .filter(DeveloperApp::developer_org_id.eq(org))
            .order_by(DeveloperApp::id.desc())
            .limit(100)
            .get()
            .await?;
        let ids = apps.iter().map(|a| a.id).collect::<Vec<_>>();
        let clients = AppClient::query()
            .filter(AppClient::app_id.is_in(ids.clone()))
            .order_by(AppClient::id.desc())
            .limit(200)
            .get()
            .await?;
        let releases = AppRelease::query()
            .filter(AppRelease::app_id.is_in(ids))
            .order_by(AppRelease::id.desc())
            .limit(200)
            .get()
            .await?;
        let sandboxes = AppSandbox::query()
            .filter(AppSandbox::developer_org_id.eq(org))
            .order_by(AppSandbox::id.desc())
            .limit(100)
            .get()
            .await?;
        let totals: Vec<AppTotals> = db::query!(
            "SELECT a.id AS app_id,COUNT(i.id) FILTER(WHERE i.status='active') AS active_installs,
            COALESCE(SUM(c.total),0)::bigint AS total, COALESCE(SUM(c.denied),0)::bigint AS denied
            FROM developer_apps a LEFT JOIN app_installations i ON i.app_id=a.id
            LEFT JOIN app_request_counters c ON c.installation_id=i.id WHERE a.developer_org_id={org}
            GROUP BY a.id ORDER BY a.id DESC LIMIT 100"
        )
        .select_as()
        .await?;
        (apps, clients, releases, sandboxes, totals)
    } else {
        (vec![], vec![], vec![], vec![], vec![])
    };
    let branches = AppBranch::query()
        .filter(AppBranch::organization_id.eq(org))
        .order_by(AppBranch::id.desc())
        .limit(100)
        .get()
        .await?;
    let installations = AppInstallation::query()
        .filter(AppInstallation::organization_id.eq(org))
        .order_by(AppInstallation::id.desc())
        .limit(100)
        .get()
        .await?;
    let ids = installations.iter().map(|i| i.id).collect::<Vec<_>>();
    let current = |id, generation| {
        installations
            .iter()
            .any(|i| i.id == id && i.generation == generation && i.status == "active")
    };
    let installed_releases = AppRelease::query()
        .filter(AppRelease::id.is_in(installations.iter().map(|i| i.release_id).collect::<Vec<_>>()))
        .order_by(AppRelease::id.desc())
        .get()
        .await?;
    // A tenant needs the installed app's public name and terms, never the publisher's client list.
    let installed_apps: Vec<InstalledApp> = db::query!(
        "SELECT i.id AS installation_id,a.name,c.environment,e.developer_minor,e.platform_minor
        FROM app_installations i
        JOIN developer_apps a ON a.id=i.app_id
        JOIN app_clients c ON c.id=i.app_client_id AND c.app_id=a.id
        LEFT JOIN app_market_entitlements e ON e.installation_id=i.id AND e.generation=i.generation
            AND e.organization_id=i.organization_id AND e.branch_id=i.branch_id AND e.release_id=i.release_id
        WHERE i.organization_id={org} ORDER BY i.id DESC LIMIT 100"
    )
    .select_as()
    .await?;
    let deliveries: Vec<Delivery> = db::query!(
        "SELECT i.id AS installation_id,s.topic,d.status,d.attempts,d.response_code,d.updated_at
        FROM app_installations i
        JOIN app_event_subscriptions s ON s.installation_id=i.id AND s.generation=i.generation
            AND s.organization_id=i.organization_id AND s.branch_id=i.branch_id
        JOIN app_event_deliveries d ON d.subscription_id=s.id
        WHERE i.organization_id={org} AND i.status='active' ORDER BY d.id DESC LIMIT 50"
    )
    .select_as()
    .await?;
    let usage = AppRequestCounter::query()
        .filter(AppRequestCounter::installation_id.is_in(ids.clone()))
        .order_by(AppRequestCounter::id.desc())
        .get()
        .await?;
    let proposals: Vec<Value> = db::query!(
        "SELECT p.* FROM app_actions p JOIN app_installations i
        ON p.installation_id=i.id AND p.generation=i.generation
        WHERE i.organization_id={org} AND i.status='active' AND p.status='pending'
        ORDER BY p.id DESC LIMIT 100"
    )
    .select_as::<AppAction>()
    .await?
    .into_iter()
    .map(|p| {
        let input = serde_json::from_str::<Value>(&p.input).unwrap_or(Value::Null);
        json!({"id":p.id, "action":p.action, "status":p.status,
                "installation_id":p.installation_id, "input":input, "created_at":p.created_at})
    })
    .collect();
    let extensions: Vec<_> = AppExtension::query()
        .filter(AppExtension::installation_id.is_in(ids))
        .order_by(AppExtension::id.desc())
        .limit(100)
        .get()
        .await?
        .into_iter()
        .filter(|e| current(e.installation_id, e.generation))
        .collect();
    let activity = db::query!(
        "SELECT * FROM audit_logs WHERE organization_id={org}
        AND (action LIKE 'app.%' OR action LIKE 'app\\_%' OR action LIKE 'developer.%'
             OR action LIKE 'developer\\_app.%' OR action LIKE 'oauth.%')
        ORDER BY id DESC LIMIT 50"
    )
    .select_as::<AuditLog>()
    .await?
    .into_iter()
    .map(|e| {
        json!({"action":e.action, "resource_type":e.resource_type,
            "resource_id":e.resource_id, "created_at":e.created_at})
    })
    .collect::<Vec<_>>();
    Ok(inertia::render(
        "Developer/Index",
        props! {
            organization,enrolled,apps,clients,releases,installed_releases,installed_apps,deliveries,branches,installations,sandboxes,usage,activity,proposals,extensions,publisher_usage,
            scope_names=>host().scope_names(),is_admin=>user.is_platform_admin,
        },
    ))
}
