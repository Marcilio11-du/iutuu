use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ratings", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("course_id").constrained().cascade_on_delete();
            table.integer("score");
            table.text("comment").default("");
            table.timestamps();

            table.unique(["user_id", "course_id"]);
            table.index(["course_id"]);
        })
        .await
}
