use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Per-user locale and timezone (SPEC-024). Locale defaults to en-US;
/// timestamps stay UTC in storage and format per locale at the edge.
#[model]
pub struct UserPreference {
    pub id: i64,
    pub user_id: i64,
    #[default]
    pub locale: String,
    #[default]
    pub timezone: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl UserPreference {
    pub fn is_supported_locale(locale: &str) -> bool {
        matches!(locale, "en-US" | "pt-BR" | "es-ES")
    }
}
