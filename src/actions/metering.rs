use laravel::model::{create, update};

use laravel::time::Dates;

use crate::actions::billing;
use crate::models::{UsageCounter, UsageRecord};

/// Current billing period as `YYYY-MM` (UTC).
pub fn current_period() -> String {
    laravel::now().format("%Y-%m")
}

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
/// Note: the limit check and insert are not one atomic statement; the
/// unique idempotency key plus counter unique constraint bound duplicates,
/// and a serialized counter update is the hardening step for strict
/// concurrent quotas (tracked in SPEC-009).
pub async fn consume(organization_id: i64, metric: &str, amount: i64, idempotency_key: &str) -> laravel::Result<bool> {
    if UsageRecord::first_where(UsageRecord::idempotency_key.eq(idempotency_key))
        .await?
        .is_some()
    {
        return Ok(false);
    }

    let period = current_period();
    let used = used_in_period(organization_id, metric, &period).await?;

    let plan = billing::plan_for_organization(organization_id).await?;
    if let Some(Some(limit)) = plan.limits.get(metric)
        && used + amount > *limit
    {
        laravel::abort!(422, "Usage limit reached for {metric}.");
    }

    create!(UsageRecord {
        organization_id,
        metric,
        amount,
        period: period.clone(),
        idempotency_key,
    })
    .await?;

    match UsageCounter::first_where(
        UsageCounter::organization_id.eq(organization_id)
            & UsageCounter::metric.eq(metric)
            & UsageCounter::period.eq(period.clone()),
    )
    .await?
    {
        Some(counter) => {
            let mut counter = counter;
            let new_used = counter.used + amount;
            update!(counter { used: new_used }).await?;
        }
        None => {
            create!(UsageCounter {
                organization_id,
                metric,
                period: period.clone(),
                used: amount,
            })
            .await?;
        }
    }

    Ok(true)
}
