use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Organization;

/// Persisted subscription (SPEC-008). Provider states are mapped into the
/// internal status machine; raw provider ids are kept for reconciliation.
#[model]
pub struct Subscription {
    pub id: i64,
    pub organization_id: i64,
    pub plan_slug: String,
    #[default]
    pub status: String,
    #[default]
    pub provider: String,
    pub provider_customer_id: Option<String>,
    pub provider_subscription_id: Option<String>,
    pub current_period_end: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}
