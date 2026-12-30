use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.enumeration("role", ["admin", "student"]).default("student");
            table.boolean("active").default(true);
        })
        .await
}
