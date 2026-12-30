use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("uploads", |table| {
            table.id();
            table.foreign_id("lesson_id").constrained().cascade_on_delete();
            table.string("object_key");
            table.string("multipart_upload_id");
            table.string("filename");
            table.integer("parts_total");
            table.string("status").default("uploading");
            table.timestamps();

            table.index(["lesson_id", "status"]);
        })
        .await
}
