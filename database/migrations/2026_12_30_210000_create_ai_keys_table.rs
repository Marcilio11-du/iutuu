use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ai_keys", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.text("ciphertext");
            table.string("nonce");
            table.string("key_id");
            table.string("last4");
            table.timestamp("validated_at");
            table.timestamps();

            table.unique(["user_id"]);
        })
        .await
}
