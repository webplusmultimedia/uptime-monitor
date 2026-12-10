use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("incidents", |table| {
            table.id();
            table.foreign_id("monitor_id").constrained().cascade_on_delete();
            table.timestamp("started_at");
            table.timestamp("resolved_at").nullable();
            table.text("cause");

            table.index(["monitor_id", "started_at"]);
        })
        .await
}
