use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{AppNotification, User};

pub async fn index(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let notifications = AppNotification::query()
        .filter(AppNotification::user_id.eq(user.id))
        .order_by(AppNotification::id.desc())
        .limit(50)
        .get()
        .await?;

    let unread = AppNotification::query()
        .filter(AppNotification::user_id.eq(user.id) & AppNotification::read_at.is_null())
        .count()
        .await?;

    Ok(Json(json!({
        "notifications": notifications,
        "unread": unread,
    })))
}

pub async fn mark_read(
    user: Authenticated<User>,
    notification: AppNotification,
) -> laravel::Result<Json<serde_json::Value>> {
    // Another user's notification is hidden, never disclosed.
    if notification.user_id != user.id {
        laravel::abort!(404);
    }

    let notification_id = notification.id;
    let mut notification = notification;
    if notification.read_at.is_none() {
        update!(notification {
            read_at: Some(laravel::now().timestamp())
        })
        .await?;
    }

    Ok(Json(json!({ "read": notification_id })))
}
