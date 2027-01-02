//! Delivery leases protect concurrent queue entries. A bounded scheduler pass repairs lost enqueue operations.

use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use laravel::db;
use laravel::http::client::{Client, reqwest};
use laravel::queue::{Queueable, job};
use laravel::schedule::{self, Schedule};

use crate::actions::developer::events::{self, RECOVERY_DELAY};
use crate::models::app_event::{AppEvent, AppEventDelivery, AppEventSubscription};
use crate::support::webhooks;

const MAX_ATTEMPTS: i64 = 3;
const SEND_TIMEOUT: Duration = Duration::from_secs(8);
const LEASE: i64 = 30;

/// The queue payload contains only an outbox row identifier.
#[derive(Queueable)]
pub struct DeliverAppEvent {
    /// Outbox row to claim.
    pub delivery_id: i64,
}

#[job(tries = 3, backoff = [12.seconds(), 65.seconds()], timeout = 25.seconds())]
impl DeliverAppEvent {
    /// Atomically claim a delivery and record the outcome of one attempt.
    pub async fn handle(self) -> laravel::Result<()> {
        let id = self.delivery_id;
        let delivery = db::transaction(async |tx| {
            let now = laravel::now().timestamp().as_second();
            let lease_end = now + LEASE;
            let delivery = db::query!(
                tx,
                "UPDATE app_event_deliveries SET status = 'sending', attempts = attempts + 1,
            ready_at = {lease_end}, recover_at = {lease_end}, updated_at = CURRENT_TIMESTAMP
            WHERE id = {id} AND ready_at <= {now} AND attempts < {MAX_ATTEMPTS} RETURNING *"
            )
            .update_returning_as::<AppEventDelivery>()
            .await?;
            let Some(delivery) = delivery else {
                // An interrupted final attempt has no more send budget after its lease expires.
                let exhausted = db::query!(
                    tx,
                    "UPDATE app_event_deliveries SET status = 'failed', ready_at = NULL, recover_at = NULL,
                body_encrypted = '', updated_at = CURRENT_TIMESTAMP WHERE id = {id} AND ready_at <= {now}
                AND attempts >= {MAX_ATTEMPTS}"
                )
                .update()
                .await?;
                if exhausted > 0 {
                    db::query!(
                        tx,
                        "UPDATE app_event_attempts SET status = 'interrupted', updated_at = CURRENT_TIMESTAMP
                    WHERE delivery_id = {id} AND status = 'sending'"
                    )
                    .update()
                    .await?;
                }
                return Ok(None);
            };
            let attempt = delivery.attempts;
            if attempt > 1 {
                db::query!(
                    tx,
                    "UPDATE app_event_attempts SET status = 'interrupted', updated_at = CURRENT_TIMESTAMP
                WHERE delivery_id = {id} AND status = 'sending'"
                )
                .update()
                .await?;
            }
            db::query!(
                tx,
                "INSERT INTO app_event_attempts (delivery_id, attempt, status, created_at, updated_at)
            VALUES ({id}, {attempt}, 'sending', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
            )
            .insert()
            .await?;
            Ok(Some(delivery))
        })
        .await?;
        let Some(delivery) = delivery else { return Ok(()) };
        let outcome = match tokio::time::timeout(SEND_TIMEOUT, send(&delivery)).await {
            Ok(outcome) => outcome?,
            Err(_) => Outcome::Retry(None),
        };
        finish(delivery.id, delivery.attempts, outcome).await
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Delivered(i64),
    Cancelled,
    Failed(i64),
    Retry(Option<i64>),
}

async fn send(delivery: &AppEventDelivery) -> laravel::Result<Outcome> {
    let Some(subscription) = AppEventSubscription::find(delivery.subscription_id).await? else {
        return Ok(Outcome::Cancelled);
    };
    let Some(grant) = events::authorized(&subscription).await? else {
        return Ok(Outcome::Cancelled);
    };
    let Some(event) = AppEvent::find(delivery.app_event_id).await? else {
        return Ok(Outcome::Cancelled);
    };
    if event.organization_id != grant.organization_id
        || event.branch_id != grant.branch_id
        || event.topic != subscription.topic
        || (event.target_installation != 0
            && (event.target_installation != grant.installation_id || event.target_generation != grant.generation))
        || (event.topic == "action.completed" && event.target_installation == 0)
    {
        return Ok(Outcome::Cancelled);
    }
    let client = match destination_client(&subscription.url, &grant.environment).await {
        Ok(client) => client,
        Err(outcome) => return Ok(outcome),
    };
    // DNS may have taken time. Re-read consent and subscription immediately before handing bytes to HTTP.
    let Some(current) = AppEventSubscription::find(subscription.id).await? else {
        return Ok(Outcome::Cancelled);
    };
    if current.url != subscription.url || events::authorized(&current).await?.is_none() {
        return Ok(Outcome::Cancelled);
    }
    let timestamp = laravel::now().timestamp().as_second();
    let secret = laravel::crypt::decrypt_string(&current.secret_encrypted)?;
    let body = laravel::crypt::decrypt_string(&delivery.body_encrypted)?;
    let signature = webhooks::sign(&secret, timestamp, &body);
    let response = client
        .post(&subscription.url)
        .header("x-kit-event-id", event.event_id)
        .header("x-kit-event", event.topic)
        .header("x-kit-signature", format!("t={timestamp},v1={signature}"))
        .body(body, "application/json")
        .stream()
        .await;
    // Only headers are needed to acknowledge delivery. Drop the body without buffering it.
    let Ok(response) = response else {
        return Ok(Outcome::Retry(None));
    };
    let code = i64::from(response.status().as_u16());
    Ok(http_outcome(code))
}

fn http_outcome(code: i64) -> Outcome {
    match code {
        200..=299 => Outcome::Delivered(code),
        408 | 425 | 429 | 500..=599 => Outcome::Retry(Some(code)),
        _ => Outcome::Failed(code),
    }
}

async fn destination_client(url: &str, environment: &str) -> Result<Client, Outcome> {
    if !events::valid_url(url, environment) {
        return Err(Outcome::Cancelled);
    }
    let mut client = Client::new().configure_transport(|transport| {
        transport
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .http1_only()
            .http1_max_headers(64)
    });
    if !events::is_local_webhook(url, environment) {
        let parsed = reqwest::Url::parse(url).map_err(|_| Outcome::Cancelled)?;
        let host = parsed
            .host_str()
            .ok_or(Outcome::Cancelled)?
            .trim_matches(['[', ']'])
            .to_owned();
        let port = parsed.port_or_known_default().ok_or(Outcome::Cancelled)?;
        let addresses: Vec<_> = match host.parse::<IpAddr>() {
            Ok(ip) => vec![SocketAddr::new(ip, port)],
            Err(_) => tokio::net::lookup_host((host.as_str(), port))
                .await
                .map_err(|_| Outcome::Retry(None))?
                .take(33)
                .collect(),
        };
        if addresses.is_empty() || addresses.len() > 32 || addresses.iter().any(|a| !public_address(*a)) {
            return Err(Outcome::Cancelled);
        }
        client = client.configure_transport(move |transport| transport.resolve_to_addrs(&host, &addresses));
    }
    Ok(client)
}

fn public_address(address: SocketAddr) -> bool {
    if webhooks::validate_destination(&format!("https://{address}/")).is_err() {
        return false;
    }
    permitted_address_family(address.ip())
}

// Exclude transition, special-use and documentation ranges in addition to Kit's private-address checks.
fn permitted_address_family(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => !ip.octets().starts_with(&[192, 0, 0]),
        IpAddr::V6(ip) => {
            let [first, second, ..] = ip.segments();
            (0x2000..0x4000).contains(&first)
                && first != 0x2002
                && !(first == 0x2001 && second < 0x0200)
                && !(first == 0x3fff && second < 0x1000)
        }
    }
}

async fn finish(id: i64, attempt: i64, outcome: Outcome) -> laravel::Result<()> {
    let (status, code, ready_at) = match outcome {
        Outcome::Delivered(code) => ("delivered", Some(code), None),
        Outcome::Cancelled => ("cancelled", None, None),
        Outcome::Failed(code) => ("failed", Some(code), None),
        Outcome::Retry(code) if attempt >= MAX_ATTEMPTS => ("failed", code, None),
        Outcome::Retry(code) => {
            let ready_at = laravel::now().timestamp().as_second() + if attempt == 1 { 10 } else { 60 };
            ("retrying", code, Some(ready_at))
        }
    };
    let recover_at = ready_at.map(|time| time + RECOVERY_DELAY);
    let terminal = ready_at.is_none();
    let recorded = db::transaction(async |tx| {
        let changed = db::query!(tx,
            "UPDATE app_event_deliveries SET status = {status}, response_code = {code},
            body_encrypted = CASE WHEN {terminal} THEN '' ELSE body_encrypted END,
            ready_at = {ready_at}, recover_at = {recover_at}, updated_at = CURRENT_TIMESTAMP
            WHERE id = {id} AND status = 'sending' AND attempts = {attempt}"
        ).update().await?;
        if changed > 0 {
            db::query!(tx, "UPDATE app_event_attempts SET status = {status}, response_code = {code}, updated_at = CURRENT_TIMESTAMP
                WHERE delivery_id = {id} AND attempt = {attempt}").update().await?;
        }
        Ok(changed > 0)
    }).await?;
    if recorded && !terminal {
        laravel::abort!(502, "Webhook delivery will retry.");
    }
    Ok(())
}

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(recover_due).every_minute();
}

/// Recover up to 64 orphaned or expired deliveries per pass on the existing Kit scheduler.
pub async fn recover_due() -> laravel::Result<()> {
    let now = laravel::now().timestamp().as_second();
    let next_check = now + RECOVERY_DELAY;
    let ids: Vec<i64> = AppEventDelivery::query()
        .filter(AppEventDelivery::recover_at.le(now))
        .order_by(AppEventDelivery::recover_at.asc())
        .order_by(AppEventDelivery::id.asc())
        .limit(64)
        .pluck(AppEventDelivery::id)
        .await?;
    for id in ids {
        let claimed = db::query!(
            "UPDATE app_event_deliveries SET recover_at = {next_check}
            WHERE id = {id} AND recover_at <= {now}"
        )
        .update()
        .await?;
        if claimed == 1 && (DeliverAppEvent { delivery_id: id }).dispatch().await.is_err() {
            tracing::warn!(delivery_id = id, "Could not process recovered webhook delivery");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_responses_and_transient_failures_are_distinct() {
        for status in [200, 201, 204, 299] {
            assert_eq!(http_outcome(status), Outcome::Delivered(status));
        }
        for status in [301, 302, 307, 308, 400, 401, 403, 404, 410, 422] {
            assert_eq!(http_outcome(status), Outcome::Failed(status));
        }
        for status in [408, 425, 429, 500, 502, 503, 504, 599] {
            assert_eq!(http_outcome(status), Outcome::Retry(Some(status)));
        }
    }

    #[test]
    fn pinned_address_set_excludes_transition_and_special_use_ranges() {
        for ip in [
            "192.0.0.8",
            "::1",
            "::192.0.2.1",
            "64:ff9b::1",
            "2001::1",
            "2002::1",
            "3fff::1",
            "fec0::1",
        ] {
            assert!(!permitted_address_family(ip.parse().unwrap()));
        }
        for ip in ["8.8.8.8", "2606:4700:4700::1111"] {
            assert!(permitted_address_family(ip.parse().unwrap()));
        }
    }
}
