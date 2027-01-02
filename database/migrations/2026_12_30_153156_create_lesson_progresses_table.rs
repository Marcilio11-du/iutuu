use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lesson_progresses", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("lesson_id").constrained().cascade_on_delete();
            table.big_integer("position_seconds").default(0);
            table.boolean("completed").default(false);
            table.timestamp("completed_at").nullable();
            table.timestamps();

            table.unique(["user_id", "lesson_id"]);
        })
        .await
}
