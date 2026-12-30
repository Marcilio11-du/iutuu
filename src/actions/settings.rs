use laravel::db::{self, col, values};

const REGISTRATION_OPEN: &str = "registration_open";

pub async fn registration_open() -> laravel::Result<bool> {
    let value: Option<String> = db::table("settings")
        .filter(col("key").eq(REGISTRATION_OPEN))
        .value("value")
        .await?;

    Ok(value.as_deref() == Some("true"))
}

pub async fn set_registration_open(open: bool) -> laravel::Result<()> {
    db::table("settings")
        .upsert(
            values! {
                key: REGISTRATION_OPEN,
                value: if open { "true" } else { "false" },
            },
            ["key"],
            ["value"],
        )
        .await?;

    Ok(())
}
