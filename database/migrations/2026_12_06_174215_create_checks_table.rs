use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("checks", |table| {
            table.id();
            table.foreign_id("monitor_id").constrained().cascade_on_delete();
            table.boolean("is_up");
            table.integer("status_code").nullable();
            table.integer("response_time_ms").nullable();
            table.text("error").nullable();
            table.timestamp("checked_at");

            table.index(["monitor_id", "checked_at"]);
        })
        .await
}
