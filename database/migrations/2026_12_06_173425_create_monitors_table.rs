use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("monitors", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.text("url");
            table.integer("interval_minutes").default(5);
            table.integer("expected_status").nullable();
            table.boolean("is_active").default(true);
            table.string("status").default("pending");
            table.integer("consecutive_failures").default(0);
            table.integer("last_response_time_ms").nullable();
            table.timestamp("last_checked_at").nullable();
            table.timestamp("next_check_at").nullable();
            table.timestamps();

            table.index(["is_active", "next_check_at"]);
        })
        .await
}
