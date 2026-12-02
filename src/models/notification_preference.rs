use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Per-user channel preferences per category (SPEC-011). Transactional
/// security notices ignore opt-outs at the producer (see actions::notify).
#[model]
pub struct NotificationPreference {
    pub id: i64,
    pub user_id: i64,
    pub category: String,
    #[default]
    pub in_app: bool,
    #[default]
    pub mail: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
