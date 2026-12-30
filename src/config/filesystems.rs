use laravel::config::filesystems::{Filesystems, S3Disk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    let account = env.get::<String>("R2_ACCOUNT_ID").unwrap_or_default();
    let access_key = env.get::<String>("R2_ACCESS_KEY_ID").unwrap_or_default();
    let secret_key = env.get::<String>("R2_SECRET_ACCESS_KEY").unwrap_or_default();
    let bucket = env.get::<String>("R2_BUCKET").unwrap_or_default();
    let endpoint = if account.is_empty() {
        String::new()
    } else {
        format!("https://{account}.r2.cloudflarestorage.com")
    };

    let mut disk = S3Disk::new(bucket, "auto")
        .credentials(access_key, secret_key)
        .endpoint(endpoint);
    if let Some(public_url) = env.get::<String>("R2_PUBLIC_URL") {
        disk = disk.public_url(public_url);
    }

    filesystems.add_disk("r2", disk);

    filesystems
}
