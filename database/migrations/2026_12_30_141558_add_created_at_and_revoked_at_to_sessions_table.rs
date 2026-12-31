use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("sessions", |table| {
            table.timestamp("created_at").use_current();
            table.timestamp("revoked_at").nullable().index();
        })
        .await
}
