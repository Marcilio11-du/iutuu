use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("project_links", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("label");
            table.string("url");
            table.string("icon").nullable();
            table.integer("position").default(0);
            table.timestamps();

            table.index(["project_id", "position"]);
        })
        .await
}
