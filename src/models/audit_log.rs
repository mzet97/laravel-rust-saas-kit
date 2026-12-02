use laravel::model::model;
use laravel::time::Timestamp;

/// Append-only audit trail (SPEC-015 slice). Never stores secrets,
/// passwords, tokens, or unnecessary financial/personal data.
#[model]
pub struct AuditLog {
    pub id: i64,
    pub organization_id: Option<i64>,
    pub user_id: Option<i64>,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
