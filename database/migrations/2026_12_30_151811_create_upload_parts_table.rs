use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("upload_parts", |table| {
            table.id();
            table.foreign_id("upload_id").constrained().cascade_on_delete();
            table.integer("part_number");
            table.string("etag");

            table.unique(["upload_id", "part_number"]);
        })
        .await
}
