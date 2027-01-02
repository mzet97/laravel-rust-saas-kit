//! Delivery outbox and immutable event identities for the optional developer platform.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("app_event_subscriptions", |table| {
            table.id();
            table
                .foreign_id("installation_id")
                .references("app_installations")
                .cascade_on_delete();
            table.big_integer("generation");
            table
                .foreign_id("organization_id")
                .references("organizations")
                .cascade_on_delete();
            table
                .foreign_id("branch_id")
                .references("app_branches")
                .cascade_on_delete();
            table.string("topic");
            table.text("url");
            table.text("secret_encrypted");
            // NULL frees the topic for a replacement while preserving delivery history.
            table.big_integer("active_slot").nullable();
            table
                .unique(["installation_id", "generation", "topic", "active_slot"])
                .name("app_subscription_topic_unique");
            table
                .index(["organization_id", "branch_id", "topic", "active_slot", "id"])
                .name("app_subscription_fanout_index");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("app_events", |table| {
            table.id();
            table
                .foreign_id("organization_id")
                .references("organizations")
                .cascade_on_delete();
            table
                .foreign_id("branch_id")
                .references("app_branches")
                .cascade_on_delete();
            table.string("topic");
            table.string("event_id");
            table.big_integer("target_installation");
            table.big_integer("target_generation");
            table.string("body_hash");
            table
                .unique([
                    "organization_id",
                    "branch_id",
                    "target_installation",
                    "target_generation",
                    "topic",
                    "event_id",
                ])
                .name("app_event_audience_identity_unique");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("app_event_deliveries", |table| {
            table.id();
            table
                .foreign_id("app_event_id")
                .references("app_events")
                .cascade_on_delete();
            table
                .foreign_id("subscription_id")
                .references("app_event_subscriptions")
                .cascade_on_delete();
            table.text("body_encrypted");
            table.string("status");
            table.big_integer("attempts");
            table.big_integer("response_code").nullable();
            table.big_integer("ready_at").nullable();
            table.big_integer("recover_at").nullable();
            table.unique(["app_event_id", "subscription_id"]);
            table.index(["subscription_id", "id"]);
            table.index(["recover_at", "id"]);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("app_event_attempts", |table| {
            table.id();
            table
                .foreign_id("delivery_id")
                .references("app_event_deliveries")
                .cascade_on_delete();
            table.big_integer("attempt");
            table.string("status");
            table.big_integer("response_code").nullable();
            table.unique(["delivery_id", "attempt"]);
            table.timestamps();
        })
        .await
}
