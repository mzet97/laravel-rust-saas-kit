//! Rotating refresh credentials for confidential installations.
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("app_authorization_codes", |table| {
            table.string("refresh_hash").nullable().unique();
            table.timestamp("refresh_until").nullable();
        })
        .await
}
