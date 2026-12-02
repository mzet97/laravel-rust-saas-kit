use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Organization, User};

/// A tenant-owned file (SPEC-014). Private by default: the storage key is
/// namespaced per tenant and is never an authorization mechanism by itself.
#[model(table = "files")]
pub struct StoredFile {
    pub id: i64,
    pub organization_id: i64,
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub storage_key: String,
    #[default]
    pub size_bytes: i64,
    pub content_type: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
