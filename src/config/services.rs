use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct R2 {
    #[env("R2_ACCOUNT_ID")]
    pub account_id: Option<String>,
    #[env("R2_ACCESS_KEY_ID")]
    pub access_key_id: Option<String>,
    #[env("R2_SECRET_ACCESS_KEY")]
    pub secret_access_key: Option<String>,
    #[env("R2_BUCKET")]
    pub bucket: Option<String>,
    #[env("R2_PUBLIC_URL")]
    pub public_url: Option<String>,
}
