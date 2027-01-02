use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("activities", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.date("date");
            table.big_integer("seconds").default(0);
            table.timestamps();

            table.unique(["user_id", "date"]);
        })
        .await
}
