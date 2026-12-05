use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::actions::billing;
use crate::models::{IncomingWebhookEvent, Subscription};
use crate::support::stripe::map_stripe_status;
use crate::support::stripe_webhook;
use crate::workflows::failed_payment_recovery::FailedPaymentRecovery;

/// Receives Stripe webhooks. Signature is verified over the exact raw
/// body before any parsing or state change; events are deduplicated
/// atomically inside a transaction (`KIT-REV-03`) and only marked
/// `processed_at` once synchronization commits, so failed deliveries
/// can safely retry without silent event loss.
pub async fn receive(request: Request) -> laravel::Result<Json<serde_json::Value>> {
    let secret = match laravel::config()
        .section::<crate::config::services::Stripe>()
        .webhook_secret
        .clone()
    {
        Some(secret) if !secret.is_empty() => secret,
        _ => laravel::abort!(503, "Stripe webhooks are not configured."),
    };

    let payload = request
        .content()
        .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        .unwrap_or_default();
    let signature = request.header("stripe-signature").unwrap_or_default();

    let now_unix = laravel::now().timestamp().as_second();
    if let Err(reason) = stripe_webhook::verify_signature(&payload, signature, &secret, now_unix) {
        tracing::warn!(%reason, "rejected Stripe webhook");
        laravel::abort!(400, "{}", reason);
    }

    let event: serde_json::Value = serde_json::from_str(&payload).unwrap_or_else(|_| json!({}));
    let event_id = event["id"].as_str().unwrap_or_default().to_string();
    let event_type = event["type"].as_str().unwrap_or_default().to_string();
    let payload_hash = hex::encode(Sha256::digest(payload.as_bytes()));

    if event_id.is_empty() {
        laravel::abort!(400, "Missing event id.");
    }

    let object = event["data"]["object"].clone();
    let event_id_tx = event_id.clone();
    let event_type_tx = event_type.clone();
    let payload_hash_tx = payload_hash.clone();

    let (duplicate, recovery_subscription_id) = db::transaction_with_attempts(3, async move |tx| {
        // Claim the event row idempotently and lock it so concurrent deliveries
        // serialize cleanly. A pre-existing row with `processed_at = NULL`
        // (from an earlier failed attempt) is reprocessed instead of dropped.
        db::query!(
            tx,
            "INSERT INTO incoming_webhook_events (provider, event_id, event_type, payload_hash, created_at, updated_at) VALUES ('stripe', {event_id_tx}, {event_type_tx}, {payload_hash_tx}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP) ON CONFLICT (event_id) DO NOTHING"
        )
        .insert()
        .await?;

        let Some(mut record) = IncomingWebhookEvent::query()
            .filter(IncomingWebhookEvent::event_id.eq(event_id_tx.clone()))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(500, "Failed to claim webhook event record.");
        };

        if record.processed_at.is_some() {
            return Ok((true, None));
        }

        let recovery_sub_id = match event_type_tx.as_str() {
            "customer.subscription.created" | "customer.subscription.updated" | "customer.subscription.deleted" => {
                sync_subscription(&object, &event_type_tx).await?
            }
            "invoice.paid" => {
                if let Some(subscription_id) = object["subscription"].as_str() {
                    set_status_by_provider_id(subscription_id, "active").await?;
                }
                None
            }
            "invoice.payment_failed" => {
                if let Some(subscription_id) = object["subscription"].as_str() {
                    set_status_by_provider_id(subscription_id, "past_due").await?
                } else {
                    None
                }
            }
            _ => None,
        };

        update!(record {
            processed_at: Some(laravel::now().timestamp())
        })
        .await?;

        Ok((false, recovery_sub_id))
    })
    .await?;

    if duplicate {
        return Ok(Json(json!({ "received": true, "duplicate": true })));
    }

    if let Some(subscription_id) = recovery_subscription_id {
        FailedPaymentRecovery { subscription_id }
            .start()
            .unique(format!("payment-recovery.{subscription_id}"))
            .await?;
    }

    Ok(Json(json!({ "received": true })))
}

async fn find_by_provider_id(provider_subscription_id: &str) -> laravel::Result<Option<Subscription>> {
    Subscription::query()
        .filter(Subscription::provider_subscription_id.eq(provider_subscription_id.to_string()))
        .lock_for_update()
        .first()
        .await
}

async fn set_status_by_provider_id(provider_subscription_id: &str, status: &str) -> laravel::Result<Option<i64>> {
    if let Some(subscription) = find_by_provider_id(provider_subscription_id).await? {
        let subscription_id = subscription.id;
        let mut subscription = subscription;
        if subscription.status != status {
            update!(subscription { status: status }).await?;
        }
        return Ok(Some(subscription_id));
    }

    Ok(None)
}

fn metadata_plan_slug(object: &serde_json::Value) -> Option<&'static str> {
    object["metadata"]["plan_slug"]
        .as_str()
        .and_then(billing::plan_by_slug)
        .map(|plan| plan.slug)
}

async fn sync_subscription(object: &serde_json::Value, event_type: &str) -> laravel::Result<Option<i64>> {
    let provider_subscription_id = object["id"].as_str().unwrap_or_default();
    if provider_subscription_id.is_empty() {
        return Ok(None);
    }

    let status = if event_type == "customer.subscription.deleted" {
        "canceled".to_string()
    } else {
        map_stripe_status(object["status"].as_str().unwrap_or_default())
            .as_str()
            .to_string()
    };

    if let Some(subscription) = find_by_provider_id(provider_subscription_id).await? {
        let subscription_id = subscription.id;
        let mut subscription = subscription;
        let became_past_due = subscription.status != "past_due" && status == "past_due";
        let next_plan_slug = metadata_plan_slug(object)
            .map(str::to_string)
            .unwrap_or_else(|| subscription.plan_slug.clone());
        update!(subscription {
            status: status,
            plan_slug: next_plan_slug,
        })
        .await?;

        return Ok(became_past_due.then_some(subscription_id));
    }

    // First sight of this subscription: attach it to the organization
    // recorded in the subscription metadata at checkout time.
    let organization_id = object["metadata"]["organization_id"]
        .as_str()
        .and_then(|value| value.parse::<i64>().ok());

    if let Some(organization_id) = organization_id
        && let Some(organization) = crate::models::Organization::find(organization_id).await?
    {
        let plan_slug = match metadata_plan_slug(object) {
            Some(slug) => slug,
            None => billing::plan_for_organization(organization.id)
                .await
                .map(|plan| plan.slug)
                .unwrap_or("starter"),
        };

        let created = create!(Subscription {
            organization: &organization,
            plan_slug: plan_slug,
            status: status.clone(),
            provider: "stripe",
            provider_customer_id: object["customer"].as_str().map(str::to_string),
            provider_subscription_id: Some(provider_subscription_id.to_string()),
        })
        .await?;

        if status == "past_due" {
            return Ok(Some(created.id));
        }
    }

    Ok(None)
}
