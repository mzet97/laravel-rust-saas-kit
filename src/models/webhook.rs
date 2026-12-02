use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Organization, User};

#[model]
pub struct WebhookEndpoint {
    pub id: i64,
    pub organization_id: i64,
    pub user_id: i64,
    pub url: String,
    #[serde(skip)]
    pub secret: String,
    pub events: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl WebhookEndpoint {
    pub fn subscribes_to(&self, event: &str) -> bool {
        match &self.events {
            None => true,
            Some(events) => events.split(',').any(|e| e.trim() == event || e.trim() == "*"),
        }
    }
}

#[model]
pub struct WebhookDelivery {
    pub id: i64,
    pub webhook_endpoint_id: i64,
    pub event: String,
    #[serde(skip)]
    pub payload: String,
    #[default]
    pub status: String,
    #[default]
    pub attempts: i32,
    pub response_code: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub webhook_endpoint: BelongsTo<WebhookEndpoint>,
}
