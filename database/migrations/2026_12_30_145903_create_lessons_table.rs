use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lessons", |table| {
            table.id();
            table.foreign_id("module_id").constrained().cascade_on_delete();
            table.string("title");
            table.text("description").default("");
            table.integer("position").default(0);
            table.boolean("published").default(false);
            table.string("video_key").nullable();
            table.string("captions_key").nullable();
            table.integer("duration_seconds").default(0);
            table.timestamps();

            table.index(["module_id", "position"]);
        })
        .await
}
