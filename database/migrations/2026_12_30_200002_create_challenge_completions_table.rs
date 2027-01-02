use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("challenge_completions", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("challenge_id").constrained().cascade_on_delete();
            table.timestamp("completed_at");

            table.unique(["user_id", "challenge_id"]);
        })
        .await
}
