use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.string("title");
            table.text("cover_url").nullable();
            table.text("description");
            table.timestamps();
        })
        .await
}
