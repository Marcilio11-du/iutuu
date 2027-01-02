use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("challenges", |table| {
            table.id();
            table.foreign_id("course_id").constrained().cascade_on_delete();
            table.foreign_id("module_id").nullable().constrained().cascade_on_delete();
            table.string("title");
            table.text("body");
            table.timestamps();

            table.index(["course_id", "title"]);
        })
        .await
}
