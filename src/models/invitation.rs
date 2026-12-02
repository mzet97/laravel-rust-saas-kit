use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Organization;

#[model]
pub struct OrganizationInvitation {
    pub id: i64,
    pub organization_id: i64,
    pub email: String,
    #[default]
    pub role: String,
    #[serde(skip)]
    pub token_hash: String,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}
