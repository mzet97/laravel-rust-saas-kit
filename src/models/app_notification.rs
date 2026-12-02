use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// In-app notification (SPEC-011). Strictly per-user: listing and
/// read-marking always scope by the authenticated user.
#[model(table = "app_notifications")]
pub struct AppNotification {
    pub id: i64,
    pub user_id: i64,
    pub organization_id: Option<i64>,
    pub title: String,
    pub body: Option<String>,
    pub read_at: Option<Timestamp>,
    #[default]
    pub category: String,
    pub dedupe_key: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
