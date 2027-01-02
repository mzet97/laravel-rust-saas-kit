#![cfg(feature = "developer-platform")]

use app::actions::developer::{events, registry};
use app::actions::tenancy::ensure_initial_organization;
use app::models::User;
use app::models::app_event::AppEventDelivery;
use app::models::app_oauth::AppAuthorizationCode;
use app::models::developer::{AppBranch, AppClient, AppInstallation, AppRelease, DeveloperApp};
use app::support::developer::{Action, ApprovedAction, Capabilities, Execution};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;
use sha2::{Digest, Sha256};

const SCOPE: &str = "warehouse.reserve";
const ACTION: &str = "warehouse.reserve-pallet";
const TOPIC: &str = "warehouse.pallet-reserved";
const POINT: &str = "warehouse.pallet-panel";
const BASE_SCOPES: &str = "actions.invoke events.manage extensions.read extensions.write installation.read";
const CALLBACK: &str = "http://127.0.0.1:42324/callback";
const WEBHOOK: &str = "http://127.0.0.1:42324/webhook";

#[laravel::test(app = warehouse_app)]
async fn consumer_capabilities_are_scoped_and_approved_events_target_one_installation(
    app: Application,
) -> laravel::Result<()> {
    let _queue = laravel::queue::fake();
    let manager = User::factory().create().await?;
    let publisher = ensure_initial_organization(&manager).await?;
    app.post("/developer/accounts")
        .acting_as(&manager)
        .with_session(session(publisher.id))
        .json(json!({}))
        .await
        .assert_ok();
    let sandbox = app
        .post("/developer/sandboxes")
        .acting_as(&manager)
        .with_session(session(publisher.id))
        .json(json!({"name": "Warehouse sandbox"}))
        .await;
    let organization = sandbox.assert_ok().json()["organization_id"].as_i64().unwrap();
    let branch = create!(AppBranch {
        organization_id: organization,
        name: "Receiving"
    })
    .await?;

    let full_scopes = format!("{BASE_SCOPES} {SCOPE}");
    let target = install(&manager, publisher.id, &branch, "Warehouse receiver", &full_scopes).await?;
    let neighbor = install(&manager, publisher.id, &branch, "Neighbor receiver", &full_scopes).await?;
    let token = bearer(&target, &full_scopes).await?;
    let limited = bearer(&target, BASE_SCOPES).await?;
    let neighbor_token = bearer(&neighbor, &full_scopes).await?;
    let base = api_base(&target);
    let neighbor_base = api_base(&neighbor);
    let actions = format!("{base}/actions");
    let extensions = format!("{base}/extensions");
    let webhooks = format!("{base}/webhooks");

    app.get(&base)
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path_where("scopes", |scopes: Vec<String>| {
            scopes.iter().any(|scope| scope == SCOPE)
        });
    app.get(&base)
        .token(&limited)
        .await
        .assert_ok()
        .assert_json_path("scopes", BASE_SCOPES.split_ascii_whitespace().collect::<Vec<_>>());
    for (credential, visible) in [
        (&token, json!(["installation.note", ACTION])),
        (&limited, json!(["installation.note"])),
    ] {
        app.get(&actions)
            .token(credential)
            .await
            .assert_ok()
            .assert_json_path("actions", visible)
            .assert_json_path("approval_required", true);
    }

    let proposal = json!({"action": ACTION, "input": {"units": 3}, "idempotency_key": "receiving-01"});
    let extension = json!({"point": POINT, "label": "Pallet panel", "path": "/pallets"});
    let webhook = json!({"topic": TOPIC, "url": WEBHOOK});
    for (path, body) in [(&actions, &proposal), (&extensions, &extension), (&webhooks, &webhook)] {
        app.post(path).token(&limited).json(body).await.assert_forbidden();
    }

    let subscription = app.post(&webhooks).token(&token).json(&webhook).await;
    let subscription_id = subscription.assert_ok().json()["id"].as_i64().unwrap();
    app.post(format!("{neighbor_base}/webhooks"))
        .token(&neighbor_token)
        .json(&webhook)
        .await
        .assert_ok();

    app.post(&extensions)
        .token(&token)
        .json(&extension)
        .await
        .assert_ok()
        .assert_json_path("point", POINT);
    app.get(&extensions)
        .token(&token)
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.point", POINT);
    app.get(&extensions)
        .token(&limited)
        .await
        .assert_ok()
        .assert_json_count(0);

    app.post(&actions)
        .token(&token)
        .json(json!({"action": ACTION, "input": {"units": 0}, "idempotency_key": "invalid-units"}))
        .await
        .assert_unprocessable();

    let pending = app.post(&actions).token(&token).json(&proposal).await;
    pending
        .assert_ok()
        .assert_json_path("status", "pending")
        .assert_json_path("output", Value::Null);
    let proposal_id = pending.json()["id"].as_i64().unwrap();
    let event_id = format!("pallet-{proposal_id}");
    app.assert_database_missing("app_events", json!({"topic": TOPIC, "event_id": event_id}))
        .await;

    let output = json!({"reserved_units": 3});
    app.post(format!("/developer/actions/{proposal_id}/decision"))
        .acting_as(&manager)
        .with_session(session(organization))
        .json(json!({"decision": "approve"}))
        .await
        .assert_ok()
        .assert_json_path("status", "completed")
        .assert_json_path("output", &output);
    app.get(format!("{actions}/{proposal_id}"))
        .token(&limited)
        .await
        .assert_forbidden();

    let log = app.get(format!("{base}/deliveries")).token(&token).await;
    log.assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.subscription_id", subscription_id)
        .assert_json_path("0.topic", TOPIC)
        .assert_json_path("0.event_id", &event_id)
        .assert_json_path("0.status", "pending");
    app.get(format!("{neighbor_base}/deliveries"))
        .token(&neighbor_token)
        .await
        .assert_ok()
        .assert_json_count(0);

    let delivery = AppEventDelivery::find_or_fail(log.json()[0]["id"].as_i64().unwrap()).await?;
    app.assert_database_has(
        "app_events",
        json!({
            "id": delivery.app_event_id, "organization_id": organization, "branch_id": branch.id,
            "topic": TOPIC, "event_id": event_id, "target_installation": target.id, "target_generation": target.generation
        }),
    )
    .await;
    let envelope: Value = serde_json::from_str(&laravel::crypt::decrypt_string(&delivery.body_encrypted)?)?;
    assert_eq!(
        envelope,
        json!({"id": event_id, "topic": TOPIC, "organization_id": organization, "branch_id": branch.id, "data": output})
    );

    Ok(())
}

fn warehouse_app() -> Application {
    let mut host = Capabilities::kit();
    host.scope(SCOPE);
    host.action(
        ACTION,
        Action {
            scope: SCOPE,
            validate: |input| input["units"].as_u64().is_some_and(|units| (1..=20).contains(&units)),
            execute: reserve_pallet,
        },
    );
    host.event(TOPIC, SCOPE);
    host.extension(POINT, SCOPE);
    host.install();

    app::testing::configure()
        .with_env("DEVELOPER_LOCAL_WEBHOOK", WEBHOOK)
        .with_env("DEVELOPER_REQUESTS_PER_MINUTE", "60")
        .create()
}

fn reserve_pallet(approved: ApprovedAction) -> Execution {
    Box::pin(async move {
        let output = json!({"reserved_units": approved.input["units"]});
        let event_id = format!("pallet-{}", approved.action_id);
        events::emit_for(&approved.grant, TOPIC, &event_id, output.clone()).await?;
        Ok(output)
    })
}

fn session(organization_id: i64) -> Value {
    json!({"mfa.verified": true, "active_organization_id": organization_id})
}

async fn install(
    manager: &User,
    publisher_id: i64,
    branch: &AppBranch,
    name: &str,
    scopes: &str,
) -> laravel::Result<AppInstallation> {
    let app = create!(DeveloperApp {
        developer_org_id: publisher_id,
        name,
        visibility: "private",
        kind: "service",
        status: "active",
    })
    .await?;
    let client = create!(AppClient {
        app_id: app.id,
        environment: "development",
        client_id: format!("warehouse-fixture-{}", app.id),
        secret_hash: "unused-test-hash",
        redirect_uri: CALLBACK,
        generation: 1_i64,
    })
    .await?;
    let release = create!(AppRelease {
        app_id: app.id,
        version: 1_i64,
        api_version: "v1",
        scopes,
        status: "draft",
        description: "Warehouse integration fixture",
        price_minor: 0_i64,
        currency: "USD",
    })
    .await?;

    db::transaction(async |_| {
        registry::install(branch.organization_id, manager.id, &client, &release, branch.id, scopes).await
    })
    .await
}

async fn bearer(installation: &AppInstallation, scopes: &str) -> laravel::Result<String> {
    // Seed exchanged credentials so both scope sets can exercise the same live installation generation.
    let token = format!("dpt_{}", laravel::str::random(48));
    create!(AppAuthorizationCode {
        app_client_id: installation.app_client_id,
        app_installation_id: installation.id,
        client_generation: 1_i64,
        installation_generation: installation.generation,
        code_hash: hex::encode(Sha256::digest(format!("code:{token}"))),
        refresh_hash: None::<String>,
        refresh_until: None::<laravel::time::Timestamp>,
        token_hash: Some(hex::encode(Sha256::digest(&token))),
        code_challenge: "unused-after-exchange",
        redirect_uri: CALLBACK,
        scopes,
        api_version: "v1",
        exchanged: true,
        expires_at: (laravel::now() + 5.minutes()).timestamp(),
    })
    .await?;
    Ok(token)
}

fn api_base(installation: &AppInstallation) -> String {
    format!(
        "/api/platform/v1/organizations/{}/branches/{}/installations/{}",
        installation.organization_id, installation.branch_id, installation.id
    )
}
