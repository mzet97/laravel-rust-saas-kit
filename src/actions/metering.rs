use laravel::db;
use laravel::model::{create, update};
use laravel::time::Dates;

use crate::actions::billing;
use crate::models::{UsageCounter, UsageRecord};

/// Current billing period as `YYYY-MM` (UTC).
pub fn current_period() -> String {
    laravel::now().format("%Y-%m")
}

/// Used in period.
pub async fn used_in_period(organization_id: i64, metric: &str, period: &str) -> laravel::Result<i64> {
    let counter = UsageCounter::first_where(
        UsageCounter::organization_id.eq(organization_id)
            & UsageCounter::metric.eq(metric)
            & UsageCounter::period.eq(period),
    )
    .await?;

    Ok(counter.map(|c| c.used).unwrap_or(0))
}

/// Records consumption idempotently and enforces the plan limit for the
/// metric when the plan defines one. Returns `true` when a new record was
/// written, `false` when the idempotency key was already recorded.
///
/// Atomicity (SPEC-009 hardening): the idempotency check, limit check,
/// record insert and counter update run in one transaction that locks the
/// counter row `FOR UPDATE`, with automatic retries on deadlock — so
/// concurrent requests cannot jointly exceed a defined limit, and a
/// rejected consumption writes nothing.
pub async fn consume(organization_id: i64, metric: &str, amount: i64, idempotency_key: &str) -> laravel::Result<bool> {
    if amount <= 0 {
        laravel::abort!(422, "Usage amount must be positive.");
    }

    let period = current_period();
    let metric = metric.to_string();
    let idempotency_key = idempotency_key.to_string();

    db::transaction_with_attempts(3, async |tx| {
        if UsageRecord::first_where(UsageRecord::idempotency_key.eq(idempotency_key.clone()))
            .await?
            .is_some()
        {
            return Ok(false);
        }

        // Ensure the counter row exists idempotently so concurrent cold bursts
        // in a new period never collide on the unique (organization_id, metric, period) key.
        db::query!(
            tx,
            "INSERT INTO usage_counters (organization_id, metric, period, used, created_at, updated_at) VALUES ({organization_id}, {metric}, {period}, 0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP) ON CONFLICT (organization_id, metric, period) DO NOTHING"
        )
        .insert()
        .await?;

        // Lock the counter row for the rest of the transaction: every
        // concurrent consumer of this tenant+metric serializes here.
        let Some(mut counter) = UsageCounter::query()
            .filter(
                UsageCounter::organization_id.eq(organization_id)
                    & UsageCounter::metric.eq(metric.clone())
                    & UsageCounter::period.eq(period.clone()),
            )
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(500, "Failed to lock usage counter.");
        };

        let plan = billing::plan_for_organization(organization_id).await?;
        let limit = plan.limits.get(metric.as_str()).copied().flatten();
        let Some(new_used) = counter.used.checked_add(amount) else {
            laravel::abort!(422, "Usage counter overflow for {metric}.");
        };

        if let Some(limit) = limit
            && new_used > limit
        {
            laravel::abort!(422, "Usage limit reached for {metric}.");
        }

        create!(UsageRecord {
            organization_id,
            metric: metric.clone(),
            amount,
            period: period.clone(),
            idempotency_key: idempotency_key.clone(),
        })
        .await?;

        update!(counter { used: new_used }).await?;

        Ok(true)
    })
    .await
}
