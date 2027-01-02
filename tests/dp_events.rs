#![cfg(feature = "developer-platform")]

use app::actions::developer::events::{emit, emit_for};
use app::actions::{developer, tenancy};
use app::jobs::app_delivery::{DeliverAppEvent, recover_due};
use app::models::User;
use app::models::app_event::{AppEvent, AppEventDelivery, AppEventSubscription};
use app::models::developer::*;
use app::support::developer::Grant;
use app::support::webhooks;
use laravel::db;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

const WEBHOOK: &str = "http://127.0.0.1:42321/webhook";
const CALLBACK: &str = "http://127.0.0.1:42321/callback";
const TOPIC: &str = "action.completed";
const SCOPES: &str = "events.manage events.read";

fn local_app() -> Application {
    app::testing::configure()
        .with_env("DEVELOPER_LOCAL_WEBHOOK", WEBHOOK)
        .create()
}

async fn branch() -> laravel::Result<(User, AppBranch)> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    create!(DeveloperAccount {
        user_id: owner.id,
        organization_id: org.id
    })
    .await?;
    create!(AppSandbox {
        organization_id: org.id,
        developer_org_id: org.id
    })
    .await?;
    let branch = create!(AppBranch {
        organization_id: org.id,
        name: "test"
    })
    .await?;
    Ok((owner, branch))
}

async fn install(owner: &User, branch: &AppBranch, scopes: &str) -> laravel::Result<Grant> {
    let app = create!(DeveloperApp {
        developer_org_id: branch.organization_id,
        name: "Sample receiver",
        visibility: "private",
        kind: "service",
        status: "active"
    })
    .await?;
    let client = create!(AppClient {
        app_id: app.id,
        environment: "development",
        client_id: format!("synthetic-{}", app.id),
        secret_hash: "unused-test-hash",
        redirect_uri: CALLBACK,
        generation: 1_i64
    })
    .await?;
    let release = create!(AppRelease {
        app_id: app.id,
        version: 1_i64,
        api_version: "v1",
        scopes,
        status: "released",
        description: "Fixture",
        price_minor: 0_i64,
        currency: "USD"
    })
    .await?;
    let installation = create!(AppInstallation {
        app_id: app.id,
        app_client_id: client.id,
        release_id: release.id,
        organization_id: branch.organization_id,
        branch_id: branch.id,
        approved_by: owner.id,
        scopes,
        status: "active",
        generation: 1_i64
    })
    .await?;
    Ok(developer::grant(installation.id, 1)
        .await?
        .expect("active fixture installation"))
}

async fn subscription(grant: &Grant) -> laravel::Result<AppEventSubscription> {
    create!(AppEventSubscription {
        installation_id: grant.installation_id,
        generation: grant.generation,
        organization_id: grant.organization_id,
        branch_id: grant.branch_id,
        topic: TOPIC,
        url: WEBHOOK,
        active_slot: Some(1_i64),
        secret_encrypted: laravel::crypt::encrypt_string("synthetic-test-secret")?,
    })
    .await
}

async fn delivery(subscription_id: i64) -> laravel::Result<AppEventDelivery> {
    AppEventDelivery::query()
        .filter(AppEventDelivery::subscription_id.eq(subscription_id))
        .order_by(AppEventDelivery::id.desc())
        .first()
        .await
        .map(|row| row.expect("delivery present"))
}

#[laravel::test(app = local_app)]
async fn targeted_publication_is_atomic_and_isolated(_app: Application) -> laravel::Result<()> {
    let _queue = laravel::queue::fake();
    let (owner, branch) = branch().await?;
    let first = install(&owner, &branch, SCOPES).await?;
    let other = install(&owner, &branch, SCOPES).await?;
    let restricted = install(&owner, &branch, "events.manage").await?;
    subscription(&first).await?;
    subscription(&other).await?;
    subscription(&restricted).await?;
    let payload = json!({"result":"private"});
    let rolled_back: laravel::Result<()> = db::transaction(async |_| {
        assert_eq!(emit_for(&first, TOPIC, "op-1", payload.clone()).await?, 1);
        Err(laravel::abort(409))
    })
    .await;
    assert!(rolled_back.is_err());
    assert_eq!(AppEvent::query().count().await?, 0);
    assert_eq!(AppEventDelivery::query().count().await?, 0);

    assert_eq!(emit_for(&first, TOPIC, "op-1", payload.clone()).await?, 1);
    assert_eq!(emit_for(&first, TOPIC, "op-1", payload.clone()).await?, 0);
    assert_eq!(
        emit_for(&first, TOPIC, "op-1", json!({"changed":true}))
            .await
            .unwrap_err()
            .status()
            .as_u16(),
        409
    );
    assert_eq!(AppEventDelivery::query().count().await?, 1);
    // Independent installation-local operation IDs cannot suppress each other's callbacks.
    assert_eq!(emit_for(&other, TOPIC, "op-1", payload.clone()).await?, 1);
    assert_eq!(emit_for(&restricted, TOPIC, "op-1", payload.clone()).await?, 0);
    assert_eq!(
        emit(branch.organization_id, branch.id, TOPIC, "op-2", payload)
            .await
            .unwrap_err()
            .status()
            .as_u16(),
        422
    );
    assert_eq!(AppEventDelivery::query().count().await?, 2);
    // A scope alone cannot route events across branch or organization boundaries.
    let sibling = create!(AppBranch {
        organization_id: branch.organization_id,
        name: "sibling"
    })
    .await?;
    let sibling_grant = install(&owner, &sibling, SCOPES).await?;
    let sibling_sub = subscription(&sibling_grant).await?;
    let (other_owner, foreign) = self::branch().await?;
    let foreign_grant = install(&other_owner, &foreign, SCOPES).await?;
    let foreign_sub = subscription(&foreign_grant).await?;
    emit_for(&first, TOPIC, "isolated", json!({})).await?;
    for subscription in [sibling_sub.id, foreign_sub.id] {
        assert_eq!(
            AppEventDelivery::query()
                .filter(AppEventDelivery::subscription_id.eq(subscription))
                .count()
                .await?,
            0
        );
    }
    Ok(())
}

#[laravel::test(app = local_app)]
async fn signatures_retries_and_duplicates_preserve_the_event_identity(app: Application) -> laravel::Result<()> {
    let _queue = laravel::queue::fake();
    let http = client::fake()
        .with(WEBHOOK, client::sequence().push(503).push(204))
        .prevent_stray_requests();
    let (owner, branch) = branch().await?;
    let grant = install(&owner, &branch, SCOPES).await?;
    let subscription = subscription(&grant).await?;
    emit_for(&grant, TOPIC, "signed-1", json!({"value":42})).await?;
    let pending = delivery(subscription.id).await?;
    assert!(!pending.body_encrypted.contains("signed-1"));
    let job = || DeliverAppEvent {
        delivery_id: pending.id,
    };
    assert!(job().handle().await.is_err());
    job().handle().await?;
    http.assert_sent_count(1);
    let retrying = delivery(subscription.id).await?;
    assert_eq!(retrying.status, "retrying");
    assert_eq!(retrying.response_code, Some(503));
    app.travel(15.seconds());
    job().handle().await?;
    job().handle().await?;
    http.assert_sent_count(2);
    for request in http.sent() {
        assert_eq!(request.header("x-kit-event-id"), Some("signed-1"));
        assert_eq!(request.header("x-kit-event"), Some(TOPIC));
        let body = std::str::from_utf8(request.body()).unwrap();
        let (unix, mac) = request
            .header("x-kit-signature")
            .unwrap()
            .strip_prefix("t=")
            .unwrap()
            .split_once(",v1=")
            .unwrap();
        assert_eq!(
            mac,
            webhooks::sign("synthetic-test-secret", unix.parse().unwrap(), body)
        );
        let envelope: serde_json::Value = serde_json::from_str(body).unwrap();
        assert_eq!(envelope["id"], "signed-1");
        assert_eq!(envelope["data"]["value"], 42);
    }
    let finished = delivery(subscription.id).await?;
    assert_eq!(finished.status, "delivered");
    assert_eq!(finished.attempts, 2);
    assert_eq!(finished.response_code, Some(204));
    let delivery_id = finished.id;
    let codes =
        db::query!("SELECT response_code FROM app_event_attempts WHERE delivery_id = {delivery_id} ORDER BY attempt")
            .select()
            .await?;
    assert_eq!(codes.len(), 2);
    assert_eq!(codes[0].try_get::<i64>("response_code")?, 503);
    assert_eq!(codes[1].try_get::<i64>("response_code")?, 204);
    assert!(finished.body_encrypted.is_empty());
    Ok(())
}

#[laravel::test(app = local_app)]
async fn fewer_permissions_or_uninstallation_cancel_waiting_callbacks(_app: Application) -> laravel::Result<()> {
    let _queue = laravel::queue::fake();
    let http = client::fake().prevent_stray_requests();
    let (owner, branch) = branch().await?;
    let mut grant = install(&owner, &branch, SCOPES).await?;
    let sub = subscription(&grant).await?;
    let id = grant.installation_id;
    let mut installation = AppInstallation::find_or_fail(id).await?;
    emit_for(&grant, TOPIC, "before-revoke", json!({})).await?;
    update!(installation {
        scopes: "events.manage"
    })
    .await?;
    let job = DeliverAppEvent {
        delivery_id: delivery(sub.id).await?.id,
    };
    job.handle().await?;
    assert_eq!(delivery(sub.id).await?.status, "cancelled");

    update!(installation { scopes: SCOPES }).await?;
    emit_for(&grant, TOPIC, "before-uninstall", json!({})).await?;
    update!(installation {
        status: "uninstalled",
        generation: 2_i64
    })
    .await?;
    DeliverAppEvent {
        delivery_id: delivery(sub.id).await?.id,
    }
    .handle()
    .await?;
    assert_eq!(delivery(sub.id).await?.status, "cancelled");
    grant.generation = 2;
    assert_eq!(emit_for(&grant, TOPIC, "after-uninstall", json!({})).await?, 0);
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = local_app)]
async fn outbox_recovery_requeues_and_stops_at_the_budget(app: Application) -> laravel::Result<()> {
    let queue = laravel::queue::fake();
    let http = client::fake().with(WEBHOOK, 503).prevent_stray_requests();
    let (owner, branch) = branch().await?;
    let grant = install(&owner, &branch, SCOPES).await?;
    let sub = subscription(&grant).await?;
    emit_for(&grant, TOPIC, "lost-enqueue", json!({})).await?;
    let row = delivery(sub.id).await?;
    let job = || DeliverAppEvent { delivery_id: row.id };
    app.travel(3.minutes());
    recover_due().await?;
    queue.assert_pushed_where::<DeliverAppEvent>(|job| job.delivery_id == row.id);
    assert!(job().handle().await.is_err());
    app.travel(15.seconds());
    assert!(job().handle().await.is_err());
    app.travel(65.seconds());
    job().handle().await?;
    job().handle().await?;
    http.assert_sent_count(3);
    let row = delivery(sub.id).await?;
    assert_eq!(row.status, "failed");
    assert_eq!(row.attempts, 3);
    assert!(row.recover_at.is_none());
    Ok(())
}

#[laravel::test(app = local_app)]
async fn expired_delivery_leases_preserve_history_and_never_exceed_three_attempts(
    app: Application,
) -> laravel::Result<()> {
    let _queue = laravel::queue::fake();
    let http = client::fake().with(WEBHOOK, 204).prevent_stray_requests();
    let (owner, branch) = branch().await?;
    let grant = install(&owner, &branch, SCOPES).await?;
    let sub = subscription(&grant).await?;
    app.freeze_time();
    for attempts in [1_i64, 3] {
        emit_for(&grant, TOPIC, &format!("paused-{attempts}"), json!({})).await?;
        let id = delivery(sub.id).await?.id;
        let lease_end = laravel::now().timestamp().as_second() + 30;
        // Model a worker exiting after it committed the claim but before recording the HTTP result.
        db::query!(
            "UPDATE app_event_deliveries SET status='sending',attempts={attempts},
             ready_at={lease_end},recover_at={lease_end} WHERE id={id}"
        )
        .update()
        .await?;
        db::query!(
            "INSERT INTO app_event_attempts (delivery_id,attempt,status,created_at,updated_at)
             SELECT {id},n,CASE WHEN n={attempts} THEN 'sending' ELSE 'interrupted' END,
             CURRENT_TIMESTAMP,CURRENT_TIMESTAMP FROM generate_series(1::bigint,{attempts}) n"
        )
        .insert()
        .await?;
        let job = || DeliverAppEvent { delivery_id: id };
        job().handle().await?;
        assert_eq!(delivery(sub.id).await?.status, "sending");
        app.travel(31.seconds());
        recover_due().await?;
        job().handle().await?;
        job().handle().await?;
        let row = delivery(sub.id).await?;
        assert!(row.ready_at.is_none() && row.recover_at.is_none() && row.body_encrypted.is_empty());
        let history = db::query!("SELECT status FROM app_event_attempts WHERE delivery_id={id} ORDER BY attempt")
            .select_as::<String>()
            .await?;
        if attempts == 1 {
            assert_eq!((row.status.as_str(), row.attempts), ("delivered", 2));
            assert_eq!(history, ["interrupted", "delivered"]);
        } else {
            assert_eq!((row.status.as_str(), row.attempts), ("failed", 3));
            assert_eq!(history, ["interrupted", "interrupted", "interrupted"]);
        }
    }
    http.assert_sent_count(1);
    Ok(())
}

#[laravel::test(app = local_app)]
async fn suspending_an_app_cancels_queued_callbacks_even_after_reinstatement(app: Application) -> laravel::Result<()> {
    let _queue = laravel::queue::fake();
    let http = client::fake().prevent_stray_requests();
    let (owner, branch) = branch().await?;
    let grant = install(&owner, &branch, SCOPES).await?;
    let sub = subscription(&grant).await?;
    emit_for(&grant, TOPIC, "before-suspension", json!({})).await?;
    let id = delivery(sub.id).await?.id;
    let reviewer = User::factory().platform_admin().create().await?;
    for status in ["suspended", "active"] {
        app.post(format!("/developer/apps/{}/suspension", grant.app_id))
            .acting_as(&reviewer)
            .with_session(json!({"mfa.verified":true}))
            .json(json!({"status":status}))
            .await
            .assert_ok();
    }
    DeliverAppEvent { delivery_id: id }.handle().await?;
    let row = delivery(sub.id).await?;
    assert_eq!(row.status, "cancelled");
    assert!(row.body_encrypted.is_empty());
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = local_app)]
async fn every_subscription_endpoint_requires_installation_credentials(app: Application) {
    let base = "/api/platform/v1/organizations/1/branches/1/installations/1";
    app.get(format!("{base}/webhooks")).await.assert_unauthorized();
    app.post(format!("{base}/webhooks"))
        .json(json!({"url":WEBHOOK,"topic":TOPIC}))
        .await
        .assert_unauthorized();
    app.delete(format!("{base}/webhooks/1")).await.assert_unauthorized();
    app.get(format!("{base}/deliveries")).await.assert_unauthorized();
    app.get(format!("{base}/deliveries/1/attempts"))
        .await
        .assert_unauthorized();
}
