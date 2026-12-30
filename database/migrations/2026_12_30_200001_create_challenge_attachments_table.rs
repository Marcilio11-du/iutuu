use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("challenge_attachments", |table| {
            table.id();
            table.foreign_id("challenge_id").constrained().cascade_on_delete();
            table.string("label");
            table.string("url");
            table.integer("position").default(0);
            table.timestamps();

            table.index(["challenge_id", "position"]);
        })
        .await
}
