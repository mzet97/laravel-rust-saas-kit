//! Durable webhook state. The installation API projects an explicit set of public fields.

use laravel::model::model;
use laravel::time::Timestamp;

/// A topic and receiver authorized under a particular installation consent.
#[model]
pub struct AppEventSubscription {
    /// Internal primary key.
    pub id: i64,
    /// Installation that defines the tenant and permission boundary.
    pub installation_id: i64,
    /// Revision used to invalidate stale authority.
    pub generation: i64,
    /// Organization owning this record.
    pub organization_id: i64,
    /// Branch within the installing organization.
    pub branch_id: i64,
    /// Host-registered event name.
    pub topic: String,
    /// Destination URL validated before each delivery.
    pub url: String,
    /// Encrypted signing secret, cleared on unsubscribe.
    #[serde(skip)]
    pub secret_encrypted: String,
    /// Set while the subscription owns its unique topic slot.
    pub active_slot: Option<i64>,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}

/// Immutable identity shared by all deliveries of one published event.
#[model]
pub struct AppEvent {
    /// Internal primary key.
    pub id: i64,
    /// Organization owning this record.
    pub organization_id: i64,
    /// Branch within the installing organization.
    pub branch_id: i64,
    /// Host-registered event name.
    pub topic: String,
    /// Publisher-supplied event identity within its audience.
    pub event_id: String,
    /// Installation audience, zero for a branch-wide event.
    pub target_installation: i64,
    /// Target consent generation, zero for a branch-wide event.
    pub target_generation: i64,
    /// Digest used to reject conflicting event retries.
    pub body_hash: String,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}

/// An installation delivery. Terminal rows retain only diagnostic metadata.
#[model]
pub struct AppEventDelivery {
    /// Internal primary key.
    pub id: i64,
    /// Event being delivered.
    pub app_event_id: i64,
    /// Subscription defining the receiver and signing key.
    pub subscription_id: i64,
    /// Encrypted payload, cleared when delivery terminates.
    #[serde(skip)]
    pub body_encrypted: String,
    /// Current lifecycle state.
    pub status: String,
    /// Number of claimed sends, including interrupted attempts.
    pub attempts: i64,
    /// Last receiver status, absent on transport failure.
    pub response_code: Option<i64>,
    /// Earliest Unix second for the next claim.
    pub ready_at: Option<i64>,
    /// Unix second when the scheduler may reclaim stranded work.
    pub recover_at: Option<i64>,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}
