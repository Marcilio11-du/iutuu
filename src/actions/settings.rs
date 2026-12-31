use laravel::db::{self, col, values};

const REGISTRATION_OPEN: &str = "registration_open";

async fn get_bool(key: &str) -> laravel::Result<Option<bool>> {
    let value: Option<String> = db::table("settings").filter(col("key").eq(key)).value("value").await?;

    Ok(value.as_deref().and_then(|raw| match raw {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }))
}

async fn set_bool(key: &str, value: bool) -> laravel::Result<()> {
    db::table("settings")
        .upsert(
            values! {
                key: key,
                value: if value { "true" } else { "false" },
            },
            ["key"],
            ["value"],
        )
        .await?;

    Ok(())
}

pub async fn registration_open() -> laravel::Result<bool> {
    Ok(get_bool(REGISTRATION_OPEN).await?.unwrap_or(false))
}

pub async fn set_registration_open(open: bool) -> laravel::Result<()> {
    set_bool(REGISTRATION_OPEN, open).await
}
