use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("notes", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("lesson_id").constrained().cascade_on_delete();
            table.big_integer("second").default(0);
            table.text("text");
            table.timestamps();

            table.index(["user_id", "lesson_id"]);
        })
        .await
}
