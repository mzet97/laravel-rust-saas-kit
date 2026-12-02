use laravel::model::create;

use crate::models::AppNotification;

/// Records an in-app notification for one user. Producers call this
/// explicitly at the event site (same pattern as audit recording).
pub async fn notify_user(user_id: i64, organization_id: Option<i64>, title: &str, body: &str) -> laravel::Result<()> {
    create!(AppNotification {
        user_id,
        organization_id,
        title,
        body: Some(body.to_string()),
    })
    .await?;

    Ok(())
}
