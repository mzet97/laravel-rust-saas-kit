use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Organization;

/// One metered consumption event (SPEC-009). The unique idempotency key
/// makes retries safe; counters are the period aggregates.
#[model]
pub struct UsageRecord {
    pub id: i64,
    pub organization_id: i64,
    pub metric: String,
    #[default]
    pub amount: i64,
    pub period: String,
    #[serde(skip)]
    pub idempotency_key: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}

#[model]
pub struct UsageCounter {
    pub id: i64,
    pub organization_id: i64,
    pub metric: String,
    pub period: String,
    #[default]
    pub used: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}
