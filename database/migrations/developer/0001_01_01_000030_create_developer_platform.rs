//! Forward-only schema for the optional developer platform.
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("developer_accounts", |table| {
            table.id();
            table.foreign_id("user_id").references("users").cascade_on_delete();
            table
                .foreign_id("organization_id")
                .references("organizations")
                .cascade_on_delete();
            table.timestamps();
            table.unique(["user_id", "organization_id"]);
        })
        .await?;
    tx.schema()
        .create("developer_apps", |table| {
            table.id();
            table
                .foreign_id("developer_org_id")
                .references("organizations")
                .cascade_on_delete();
            table.string("name");
            table.string("visibility");
            table.string("kind");
            table.string("status");
            table.timestamps();
            table.index(["developer_org_id", "id"]);
        })
        .await?;
    tx.schema()
        .create("app_clients", |table| {
            table.id();
            table
                .foreign_id("app_id")
                .references("developer_apps")
                .cascade_on_delete();
            table.string("environment");
            table.string("client_id");
            table.string("secret_hash");
            table.text("redirect_uri");
            table.big_integer("generation");
            table.timestamps();
            table.unique(["app_id", "environment"]);
            table.unique(["client_id"]);
        })
        .await?;
    tx.schema()
        .create("app_releases", |table| {
            table.id();
            table
                .foreign_id("app_id")
                .references("developer_apps")
                .cascade_on_delete();
            table.big_integer("version");
            table.string("api_version");
            table.text("scopes");
            table.string("status");
            table.text("description");
            table.big_integer("price_minor");
            table.string("currency");
            table.timestamps();
            table.unique(["app_id", "version"]);
            table.index(["status", "id"]);
        })
        .await?;
    tx.schema()
        .create("app_branches", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .references("organizations")
                .cascade_on_delete();
            table.string("name");
            table.timestamps();
            table.unique(["organization_id", "name"]);
            table.unique(["id", "organization_id"]);
        })
        .await?;
    tx.schema()
        .create("app_sandboxes", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .references("organizations")
                .cascade_on_delete();
            table.big_integer("developer_org_id");
            table.timestamps();
            table.unique(["organization_id"]);
            table.index(["developer_org_id"]);
        })
        .await?;
    tx.schema()
        .create("app_installations", |table| {
            table.id();
            table
                .foreign_id("app_id")
                .references("developer_apps")
                .cascade_on_delete();
            table
                .foreign_id("app_client_id")
                .references("app_clients")
                .cascade_on_delete();
            table
                .foreign_id("release_id")
                .references("app_releases")
                .cascade_on_delete();
            table
                .foreign_id("organization_id")
                .references("organizations")
                .cascade_on_delete();
            table.big_integer("branch_id");
            table.foreign_id("approved_by").references("users").cascade_on_delete();
            table.text("scopes");
            table.string("status");
            table.big_integer("generation");
            table.timestamps();
            table.unique(["app_client_id", "organization_id", "branch_id"]);
            table.index(["organization_id", "branch_id", "status"]);
            table.index(["app_id", "status"]);
            table
                .foreign(["branch_id", "organization_id"])
                .references("app_branches", ["id", "organization_id"])
                .cascade_on_delete();
        })
        .await?;
    tx.schema()
        .create("app_request_counters", |table| {
            table.id();
            table
                .foreign_id("installation_id")
                .references("app_installations")
                .cascade_on_delete();
            table.big_integer("minute");
            table.big_integer("requests");
            table.big_integer("total");
            table.big_integer("denied");
            table.timestamps();
            table.unique(["installation_id"]);
        })
        .await?;
    tx.schema()
        .create("app_actions", |table| {
            table.id();
            table
                .foreign_id("installation_id")
                .references("app_installations")
                .cascade_on_delete();
            table.big_integer("generation");
            table.string("action");
            table.string("idempotency_key");
            table.text("input");
            table.text("output");
            table.string("status");
            table.big_integer("decided_by").nullable();
            table.boolean("event_pending");
            table.timestamps();
            table.unique(["installation_id", "generation", "idempotency_key"]);
            table.index(["installation_id", "status"]);
            table.index(["event_pending", "id"]);
        })
        .await?;
    tx.schema()
        .create("app_notes", |table| {
            table.id();
            table
                .foreign_id("installation_id")
                .references("app_installations")
                .cascade_on_delete();
            table
                .foreign_id("action_id")
                .references("app_actions")
                .cascade_on_delete();
            table.text("body");
            table.timestamps();
            table.unique(["action_id"]);
        })
        .await?;
    tx.schema()
        .create("app_extensions", |table| {
            table.id();
            table
                .foreign_id("installation_id")
                .references("app_installations")
                .cascade_on_delete();
            table.big_integer("generation");
            table.string("point");
            table.string("label");
            table.text("path");
            table.timestamps();
            table.unique(["installation_id", "generation", "point"]);
        })
        .await?;
    Ok(())
}
