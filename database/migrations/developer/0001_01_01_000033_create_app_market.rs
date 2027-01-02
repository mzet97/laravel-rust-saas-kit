//! Local paid app approvals. Each approval snapshots the authorized allocation.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("app_market_submissions", |table| {
            table.id();
            table
                .foreign_id("release_id")
                .references("app_releases")
                .cascade_on_delete();
            table.big_integer("submitted_by");
            table.timestamps();
            table.unique(["release_id"]);
        })
        .await?;

    tx.schema()
        .create("app_market_entitlements", |table| {
            table.id();
            table
                .foreign_id("installation_id")
                .references("app_installations")
                .cascade_on_delete();
            table
                .foreign_id("release_id")
                .references("app_releases")
                .cascade_on_delete();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table
                .foreign_id("developer_org_id")
                .references("organizations")
                .cascade_on_delete();
            table.big_integer("branch_id");
            table.big_integer("generation");
            table.big_integer("approved_by");
            table.big_integer("price_minor");
            table.string("currency");
            table.big_integer("developer_minor");
            table.big_integer("platform_minor");
            table.timestamps();
            table.unique(["installation_id", "generation"]);
            table.index("organization_id");
            table.index("developer_org_id");
        })
        .await
}
