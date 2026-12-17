use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("game_sessions", |table| {
            table.id();
            table.foreign_id("company_id").constrained().cascade_on_delete();
            table.string("status").length(32);
            table.timestamp("started_at");
            table.timestamps();
            table.unique(["company_id"]);
        })
        .await
}
