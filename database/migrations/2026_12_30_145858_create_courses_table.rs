use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("courses", |table| {
            table.id();
            table.string("title");
            table.text("description").default("");
            table.boolean("published").default(false);
            table.timestamps();
        })
        .await
}
