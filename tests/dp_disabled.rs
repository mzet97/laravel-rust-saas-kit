#![cfg(not(feature = "developer-platform"))]

use app::models::User;
use laravel::db;
use laravel::queue::{Attempt, Job, Queueable, dispatch_sync};
use laravel::testing::prelude::*;

#[laravel::test]
async fn developer_web_routes_are_missing_for_a_signed_in_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    #[cfg(feature = "pro")]
    let session = json!({
        "mfa.verified": true,
        "active_organization_id": app::actions::tenancy::ensure_initial_organization(&user).await?.id,
    });
    #[cfg(not(feature = "pro"))]
    let session = json!({"mfa.verified": true});

    app.get("/dashboard")
        .acting_as(&user)
        .with_session(&session)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.name", &user.name)
        .equals("developer_platform", false);

    let unverified = User::factory().unverified().create().await?;
    app.get("/dashboard")
        .acting_as(&unverified)
        .with_session(json!({"mfa.verified": true}))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("developer_platform", false);

    for path in [
        "/developer",
        "/developer/apps",
        "/developer/authorize",
        "/developer/marketplace",
    ] {
        app.get(path)
            .acting_as(&user)
            .with_session(&session)
            .await
            .assert_not_found();
    }

    app.post("/developer/marketplace/installations")
        .acting_as(&user)
        .with_session(&session)
        .json(json!({}))
        .await
        .assert_not_found();

    app.post("/developer/accounts")
        .acting_as(&user)
        .with_session(&session)
        .json(json!({}))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn developer_api_contracts_are_missing(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json_path("laravel", laravel::VERSION);

    app.get("/api/platform/openapi.json").await.assert_not_found();

    for (path, body) in [
        (
            "/api/platform/oauth/token",
            json!({
                "grant_type": "authorization_code",
                "client_id": "dpc_synthetic",
                "client_secret": "dps_synthetic",
                "code": "dpa_synthetic",
                "redirect_uri": "http://127.0.0.1:11011/callback",
                "code_verifier": "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ",
            }),
        ),
        (
            "/api/platform/oauth/revoke",
            json!({
                "client_id": "dpc_synthetic",
                "client_secret": "dps_synthetic",
                "token": "dpt_synthetic",
            }),
        ),
    ] {
        app.post(path).json(body).await.assert_not_found();
    }

    let installation = "/api/platform/v1/organizations/101/branches/202/installations/303";
    for suffix in ["", "/actions", "/extensions", "/webhooks", "/deliveries"] {
        app.get(format!("{installation}{suffix}"))
            .header("accept", "application/json")
            .token("dpt_synthetic")
            .await
            .assert_not_found();
    }
}

#[laravel::test]
async fn developer_routes_and_recovery_task_are_not_registered(app: Application) {
    assert!(app.routes().iter().any(|route| route.uri == "/api/version"));
    for route in app.routes().iter() {
        assert!(
            !matches!(route.uri.as_str(), "/developer" | "/api/platform")
                && !route.uri.starts_with("/developer/")
                && !route.uri.starts_with("/api/platform/")
                && !route.handler.contains("::handlers::developer::"),
            "developer route registered: {route:?}"
        );
    }

    app.command("schedule:list --json")
        .await
        .assert_successful()
        .assert_output_contains("prune_audit_logs")
        .assert_output_missing("app_delivery")
        .assert_output_missing("recover_due");
}

#[laravel::test]
async fn the_webhook_delivery_job_is_not_registered(_app: Application) {
    let error = dispatch_sync(DeliveryRegistrationProbe)
        .await
        .expect_err("the developer delivery job should be absent");
    assert!(
        error.to_string().contains(&format!(
            "no job named `{}` is registered",
            DeliveryRegistrationProbe::NAME
        )),
        "unexpected dispatch error: {error}"
    );
}

// A probe without #[job] lets sync dispatch look up the production job name without registering it.
#[derive(Queueable)]
struct DeliveryRegistrationProbe;

impl Job for DeliveryRegistrationProbe {
    const NAME: &'static str = "app::jobs::app_delivery::DeliverAppEvent";

    async fn handle(self, _attempt: &Attempt) -> laravel::Result<()> {
        unreachable!("the probe has no registered handler")
    }
}

#[laravel::test]
async fn developer_migrations_and_tables_are_absent(app: Application) -> laravel::Result<()> {
    let connection = db::default_connection()?;
    assert!(connection.schema().has_table("users").await?);

    for table in [
        "developer_accounts",
        "developer_apps",
        "app_clients",
        "app_releases",
        "app_branches",
        "app_sandboxes",
        "app_installations",
        "app_request_counters",
        "app_actions",
        "app_notes",
        "app_extensions",
        "app_consent_requests",
        "app_authorization_codes",
        "app_event_subscriptions",
        "app_events",
        "app_event_deliveries",
        "app_event_attempts",
        "app_market_submissions",
        "app_market_entitlements",
        "app_launches",
    ] {
        assert!(
            !connection.schema().has_table(table).await?,
            "developer table exists: {table}"
        );
    }

    app.command("migrate:status")
        .await
        .assert_successful()
        .assert_output_contains("0001_01_01_000000_create_users_table")
        .assert_output_missing("0001_01_01_000030_create_developer_platform")
        .assert_output_missing("0001_01_01_000031_create_app_oauth")
        .assert_output_missing("0001_01_01_000032_create_app_events")
        .assert_output_missing("0001_01_01_000033_create_app_market")
        .assert_output_missing("0001_01_01_000034_create_app_launches")
        .assert_output_missing("0001_01_01_000035_refresh_credentials");

    Ok(())
}
