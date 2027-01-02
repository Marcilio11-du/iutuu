use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("courses", |table| {
            table.string("area").default("");
        })
        .await
}
