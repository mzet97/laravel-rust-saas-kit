//! Transient, session-bound consent requests and opaque, revocable OAuth credentials.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("app_consent_requests", |table| {
            table.id();
            table.foreign_id("app_client_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table.string("handle_hash").unique();
            table.string("session_hash");
            table.text("details");
            table.timestamp("expires_at");
            table.index(["app_client_id", "expires_at"]);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("app_authorization_codes", |table| {
            table.id();
            table.foreign_id("app_client_id").constrained().cascade_on_delete();
            table
                .foreign_id("app_installation_id")
                .constrained()
                .cascade_on_delete();
            table.big_integer("client_generation");
            table.big_integer("installation_generation");
            table.string("code_hash").unique();
            table.string("token_hash").nullable().unique();
            table.string("code_challenge");
            table.text("redirect_uri");
            table.text("scopes");
            table.string("api_version");
            table.boolean("exchanged");
            table.timestamp("expires_at");
            table.index(["app_client_id", "expires_at"]);
            table.timestamps();
        })
        .await
}
