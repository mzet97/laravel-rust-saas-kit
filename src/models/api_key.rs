use laravel::model::{BelongsTo, model};
use laravel::time::{Dates, Timestamp};

use crate::models::{Organization, User};

/// A revocable, optionally expiring API key bound to a user and tenant
/// (SPEC-017). `token_hash` never leaves the server.
#[model]
pub struct ApiKey {
    pub id: i64,
    pub organization_id: i64,
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub scopes: Option<String>,
    pub expires_at: Option<Timestamp>,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl ApiKey {
    pub fn is_expired(&self) -> bool {
        self.expires_at.is_some_and(|at| at.is_past())
    }

    pub fn allows(&self, scope: &str) -> bool {
        match &self.scopes {
            None => true,
            Some(scopes) => scopes.split(',').any(|s| s.trim() == scope || s.trim() == "*"),
        }
    }
}
