use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("processing_jobs", |table| {
            table.integer("attempts").default(0);
            table.integer("progress").default(0);
            table.timestamp("locked_at").nullable().index();
            table.string("lock_token").nullable();
            table.text("error").nullable();
        })
        .await
}
