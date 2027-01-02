//! Short-lived embedded launch tickets bound to both installation and client generations.
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("app_launches", |table| {
            table.id();
            table
                .foreign_id("extension_id")
                .references("app_extensions")
                .cascade_on_delete();
            table.string("ticket_hash").unique();
            table.big_integer("generation");
            table.big_integer("client_generation");
            table.big_integer("expires").index();
            table.timestamps();
        })
        .await
}
