use laravel::model::model;
use laravel::time::Timestamp;

/// A received provider webhook, deduplicated by (provider, event_id).
/// The payload is kept for reconciliation; it must never contain card
/// data (providers never send it) and is excluded from API responses.
#[model]
pub struct IncomingWebhookEvent {
    pub id: i64,
    pub provider: String,
    pub event_id: String,
    pub event_type: String,
    #[serde(skip)]
    pub payload: String,
    pub processed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
