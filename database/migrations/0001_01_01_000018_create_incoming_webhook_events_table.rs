use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("incoming_webhook_events", |table| {
            table.id();
            table.string("provider").index();
            table.string("event_id").unique();
            table.string("event_type").index();
            table.text("payload");
            table.timestamp("processed_at").nullable();
            table.timestamps();
        })
        .await
}
