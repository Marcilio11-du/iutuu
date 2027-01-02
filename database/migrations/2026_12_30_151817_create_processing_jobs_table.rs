use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("processing_jobs", |table| {
            table.id();
            table.foreign_id("lesson_id").constrained().cascade_on_delete();
            table.foreign_id("upload_id").constrained().cascade_on_delete();
            table.string("status").default("pending");
            table.timestamps();

            table.index(["status", "created_at"]);
        })
        .await
}
