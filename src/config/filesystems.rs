use laravel::config::filesystems::{Filesystems, S3Disk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    let bucket = env.get::<String>("R2_BUCKET").unwrap_or_default();
    let mut disk = S3Disk::new(bucket, "auto");

    if let Some(account) = env.get::<String>("R2_ACCOUNT_ID") {
        disk = disk.endpoint(format!("https://{account}.r2.cloudflarestorage.com"));
    }
    if let (Some(access_key), Some(secret_key)) = (
        env.get::<String>("R2_ACCESS_KEY_ID"),
        env.get::<String>("R2_SECRET_ACCESS_KEY"),
    ) {
        disk = disk.credentials(access_key, secret_key);
    }
    if let Some(public_url) = env.get::<String>("R2_PUBLIC_URL") {
        disk = disk.public_url(public_url);
    }

    filesystems.add_disk("r2", disk);

    filesystems
}
