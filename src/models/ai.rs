use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Organization, User};

/// Per-organization AI provider configuration (SPEC-023 BYOK).
/// The key is stored AES-256 encrypted and never serialized.
#[model]
pub struct AiProviderConfig {
    pub id: i64,
    pub organization_id: i64,
    #[default]
    pub provider: String,
    pub model: Option<String>,
    #[serde(skip)]
    pub api_key_encrypted: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}

#[model]
pub struct AiConversation {
    pub id: i64,
    pub organization_id: i64,
    pub user_id: i64,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub messages: HasMany<AiMessage>,
}

#[model]
pub struct AiMessage {
    pub id: i64,
    pub ai_conversation_id: i64,
    pub role: String,
    pub content: String,
    #[default]
    pub tokens: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub ai_conversation: BelongsTo<AiConversation>,
}
