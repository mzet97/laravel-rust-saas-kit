//! Authorization records for paid public installations.
use laravel::model::model;
use laravel::time::Timestamp;

/// One immutable authorization and revenue split per installation generation.
#[model(table = "app_market_entitlements")]
pub struct AppMarketEntitlement {
    /// Internal primary key.
    pub id: i64,
    /// Installation that defines the tenant and permission boundary.
    pub installation_id: i64,
    /// Immutable release selected by the manager.
    pub release_id: i64,
    /// Organization owning this record.
    pub organization_id: i64,
    /// Publishing organization.
    pub developer_org_id: i64,
    /// Branch within the installing organization.
    pub branch_id: i64,
    /// Revision used to invalidate stale authority.
    pub generation: i64,
    /// User who approved this generation.
    pub approved_by: i64,
    /// Gross amount in currency minor units.
    pub price_minor: i64,
    /// Three-letter uppercase currency code.
    pub currency: String,
    /// Publisher allocation in minor units.
    pub developer_minor: i64,
    /// Host allocation in minor units.
    pub platform_minor: i64,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}
