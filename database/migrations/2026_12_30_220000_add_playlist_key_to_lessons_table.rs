use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("lessons", |table| {
            table.string("playlist_key").nullable();
        })
        .await
}
