//! Tenant-bound publication and installation webhook management.

use laravel::db;
use laravel::http::client::reqwest;
use laravel::model::{create, update};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::actions::{audit, developer};
use crate::jobs::app_delivery::DeliverAppEvent;
use crate::models::app_event::{AppEventDelivery, AppEventSubscription};
use crate::models::developer::{AppBranch, AppInstallation};
use crate::support::developer::{Grant, event_scope, local_callback};
use crate::support::webhooks;

const PAGE: u64 = 64;
const MAX_SUBSCRIPTIONS: u64 = 32;
pub(crate) const RECOVERY_DELAY: i64 = 120;

pub(crate) async fn subscribe(grant: &Grant, topic: &str, url: &str) -> laravel::Result<(i64, String)> {
    let scope = required_scope(topic)?;
    if !grant.allows(scope) {
        laravel::abort!(403, "Subscription requires the topic's read scope.");
    }
    if !valid_url(url, &grant.environment) {
        laravel::abort!(422, "Webhook destination is not allowed.");
    }
    db::transaction(async |_| {
        let Some(installation) = AppInstallation::query()
            .filter(AppInstallation::id.eq(grant.installation_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404)
        };
        if installation.generation != grant.generation || installation.status != "active" {
            laravel::abort!(404);
        }
        let active = AppEventSubscription::query()
            .filter(AppEventSubscription::installation_id.eq(installation.id))
            .filter(AppEventSubscription::generation.eq(grant.generation))
            .filter(AppEventSubscription::active_slot.is_not_null());
        if active
            .clone()
            .filter(AppEventSubscription::topic.eq(topic))
            .exists()
            .await?
        {
            laravel::abort!(409, "This installation already subscribes to this topic.");
        }
        if active.count().await? >= MAX_SUBSCRIPTIONS {
            laravel::abort!(422, "Installation subscription limit reached.");
        }
        let secret = format!("whsec_{}", laravel::str::random(48));
        let subscription = create!(AppEventSubscription {
            organization_id: grant.organization_id,
            branch_id: grant.branch_id,
            installation_id: grant.installation_id,
            generation: grant.generation,
            topic,
            url,
            active_slot: Some(1_i64),
            secret_encrypted: laravel::crypt::encrypt_string(&secret)?,
        })
        .await?;
        audit::record(
            None,
            Some(grant.organization_id),
            "app.webhook.created",
            "app_event_subscription",
            Some(subscription.id),
        )
        .await?;
        Ok((subscription.id, secret))
    })
    .await
}

pub(crate) fn valid_url(url: &str, environment: &str) -> bool {
    if url.len() > 2048 || url.bytes().any(|b| b.is_ascii_control() || b.is_ascii_whitespace()) {
        return false;
    }
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return false;
    };
    if parsed.fragment().is_some() || !parsed.username().is_empty() || parsed.password().is_some() {
        return false;
    }
    is_local_webhook(url, environment) || webhooks::validate_destination(url).is_ok()
}

pub(crate) fn is_local_webhook(url: &str, environment: &str) -> bool {
    environment == "development"
        && local_callback(url)
        && reqwest::Url::parse(url).is_ok_and(|u| {
            u.scheme() == "http"
                && u.host_str() == Some("127.0.0.1")
                && u.port().is_some_and(|p| p != 0)
                && u.path() == "/webhook"
                && u.query().is_none()
                && u.fragment().is_none()
                && u.username().is_empty()
                && u.password().is_none()
        })
}

pub(crate) async fn unsubscribe(grant: &Grant, id: i64) -> laravel::Result<()> {
    db::transaction(async |tx| {
        let Some(mut subscription) = AppEventSubscription::query()
            .filter(AppEventSubscription::id.eq(id))
            .filter(AppEventSubscription::installation_id.eq(grant.installation_id))
            .filter(AppEventSubscription::generation.eq(grant.generation))
            .filter(AppEventSubscription::active_slot.is_not_null())
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404)
        };
        update!(subscription {
            active_slot: None::<i64>,
            secret_encrypted: ""
        })
        .await?;
        db::query!(
            tx,
            "UPDATE app_event_deliveries SET status = 'cancelled', body_encrypted = '', ready_at = NULL,
            recover_at = NULL, updated_at = CURRENT_TIMESTAMP WHERE subscription_id = {id} AND recover_at IS NOT NULL"
        )
        .update()
        .await?;
        db::query!(tx, "UPDATE app_event_attempts SET status = 'cancelled', updated_at = CURRENT_TIMESTAMP
            WHERE status = 'sending' AND delivery_id IN (SELECT id FROM app_event_deliveries WHERE subscription_id = {id})")
            .update().await?;
        audit::record(
            None,
            Some(grant.organization_id),
            "app.webhook.deleted",
            "app_event_subscription",
            Some(id),
        )
        .await
    })
    .await
}

/// Publish a host-defined, branch-wide topic. The built-in action result requires targeted publication.
pub async fn emit(
    organization_id: i64,
    branch_id: i64,
    topic: &str,
    event_id: &str,
    payload: Value,
) -> laravel::Result<usize> {
    if topic == "action.completed" {
        laravel::abort!(422, "Action outcomes require an installation audience.");
    }
    publish(organization_id, branch_id, None, topic, event_id, payload).await
}

/// Publish only to the specified live installation and consent generation, including inside a business transaction.
pub async fn emit_for(grant: &Grant, topic: &str, event_id: &str, payload: Value) -> laravel::Result<usize> {
    if grant.installation_id <= 0 || grant.generation < 0 {
        laravel::abort!(422, "Invalid installation audience.");
    }
    publish(
        grant.organization_id,
        grant.branch_id,
        Some((grant.installation_id, grant.generation)),
        topic,
        event_id,
        payload,
    )
    .await
}

fn required_scope(topic: &str) -> laravel::Result<&'static str> {
    if !identifier(topic, 128) {
        laravel::abort!(422, "Invalid webhook topic.");
    }
    event_scope(topic).ok_or_else(|| laravel::abort_with(422, "Unknown webhook topic."))
}

fn identifier(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max && value.bytes().all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b))
}

pub(crate) async fn authorized(subscription: &AppEventSubscription) -> laravel::Result<Option<Grant>> {
    if subscription.active_slot != Some(1) {
        return Ok(None);
    }
    let Some(scope) = event_scope(&subscription.topic) else {
        return Ok(None);
    };
    Ok(developer::grant(subscription.installation_id, subscription.generation)
        .await?
        .filter(|grant| {
            grant.organization_id == subscription.organization_id
                && grant.branch_id == subscription.branch_id
                && grant.installation_id == subscription.installation_id
                && grant.generation == subscription.generation
                && grant.allows(scope)
                && grant.allows("events.manage")
        }))
}

async fn publish(
    organization_id: i64,
    branch_id: i64,
    audience: Option<(i64, i64)>,
    topic: &str,
    event_id: &str,
    payload: Value,
) -> laravel::Result<usize> {
    required_scope(topic)?;
    if !identifier(event_id, 128) {
        laravel::abort!(422, "Invalid webhook event ID.");
    }
    let body =
        json!({"id":event_id,"topic":topic,"organization_id":organization_id,"branch_id":branch_id,"data":payload})
            .to_string();
    if body.len() > 64 * 1024 {
        laravel::abort!(422, "Webhook envelope exceeds 64 KiB.");
    }
    let body_hash = hex::encode(Sha256::digest(body.as_bytes()));
    let (target_installation, target_generation) = audience.unwrap_or((0, 0));
    db::transaction(async |tx| {
        if !AppBranch::query().filter(AppBranch::id.eq(branch_id) & AppBranch::organization_id.eq(organization_id)).exists().await? {
            laravel::abort!(404);
        }
        let inserted = db::query!(tx, "INSERT INTO app_events (organization_id, branch_id, topic, event_id, target_installation,
            target_generation, body_hash, created_at, updated_at) VALUES ({organization_id}, {branch_id}, {topic}, {event_id},
            {target_installation}, {target_generation}, {body_hash}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
            ON CONFLICT (organization_id, branch_id, target_installation, target_generation, topic, event_id) DO NOTHING RETURNING id")
            .insert_returning_id().await?;
        let Some(app_event_id) = inserted else {
            let original = db::query!(tx, "SELECT body_hash FROM app_events WHERE organization_id = {organization_id}
                AND branch_id = {branch_id} AND topic = {topic} AND event_id = {event_id}
                AND target_installation = {target_installation} AND target_generation = {target_generation}")
                .scalar::<String>().await?;
            if original.as_deref() != Some(body_hash.as_str()) {
                laravel::abort!(409, "Event ID was already used with a different payload.");
            }
            return Ok(0);
        };

        let mut matching = AppEventSubscription::query()
            .filter(AppEventSubscription::organization_id.eq(organization_id) & AppEventSubscription::branch_id.eq(branch_id))
            .filter(AppEventSubscription::topic.eq(topic))
            .filter(AppEventSubscription::active_slot.is_not_null());
        if audience.is_some() {
            matching = matching.filter(AppEventSubscription::installation_id.eq(target_installation)
                & AppEventSubscription::generation.eq(target_generation));
        }
        // A subscription created during a large fanout is eligible for the next event.
        let last_id = matching.clone().order_by(AppEventSubscription::id.desc()).first().await?.map_or(0, |s| s.id);
        let mut cursor = 0;
        let mut count = 0;
        let now = laravel::now().timestamp().as_second();
        while cursor < last_id {
            let page = matching.clone()
                .filter(AppEventSubscription::id.gt(cursor) & AppEventSubscription::id.le(last_id))
                .order_by(AppEventSubscription::id.asc()).limit(PAGE).get().await?;
            if page.is_empty() { break; }
            for subscription in page {
                cursor = subscription.id;
                if authorized(&subscription).await?.is_none() { continue; }
                let delivery = create!(AppEventDelivery {
                    app_event_id,
                    subscription_id: subscription.id,
                    body_encrypted: laravel::crypt::encrypt_string(&body)?,
                    status: "pending",
                    attempts: 0_i64,
                    ready_at: Some(now),
                    recover_at: Some(now + RECOVERY_DELAY),
                }).await?;
                let delivery_id = delivery.id;
                db::after_commit(async move || {
                    if (DeliverAppEvent { delivery_id }).dispatch().await.is_err() {
                        tracing::warn!(delivery_id, "Webhook dispatch or sync delivery failed; outbox retains state");
                    }
                    Ok(())
                }).await?;
                count += 1;
            }
        }
        Ok(count)
    }).await
}
