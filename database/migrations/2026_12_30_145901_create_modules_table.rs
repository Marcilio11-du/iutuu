use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("modules", |table| {
            table.id();
            table.foreign_id("course_id").constrained().cascade_on_delete();
            table.string("title");
            table.integer("position").default(0);
            table.timestamps();

            table.index(["course_id", "position"]);
        })
        .await
}
