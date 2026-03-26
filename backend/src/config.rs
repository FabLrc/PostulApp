use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    // Database
    pub database_url: String,

    // JWT
    pub jwt_secret: String,
    #[serde(default = "default_jwt_expiry")]
    pub jwt_expiry_hours: u64,
    #[serde(default = "default_refresh_expiry")]
    pub jwt_refresh_expiry_days: u64,

    // Discord OAuth
    pub discord_client_id: Option<String>,
    pub discord_client_secret: Option<String>,
    pub discord_redirect_uri: Option<String>,

    // Google OAuth (envoi des candidatures via Gmail)
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
    #[serde(default = "default_google_redirect_uri")]
    pub google_redirect_uri: String,

    // Claude API
    pub anthropic_api_key: Option<String>,
    #[serde(default = "default_model")]
    pub anthropic_model: String,

    // App
    #[serde(default = "default_base_url")]
    pub app_base_url: String,
    #[serde(default = "default_upload_dir")]
    pub upload_dir: String,
    #[serde(default = "default_max_upload")]
    pub max_upload_size_mb: u64,

    // Scraping
    #[serde(default = "default_scraping_interval")]
    pub scraping_interval_hours: u64,
    #[serde(default = "default_max_jobs")]
    pub scraping_max_jobs_per_run: u32,
}

fn default_jwt_expiry() -> u64 { 24 }
fn default_refresh_expiry() -> u64 { 30 }
fn default_model() -> String { "claude-sonnet-4-6".to_string() }
fn default_google_redirect_uri() -> String { "http://localhost/api/auth/google/email/callback".to_string() }
fn default_base_url() -> String { "http://localhost".to_string() }
fn default_upload_dir() -> String { "/app/uploads".to_string() }
fn default_max_upload() -> u64 { 10 }
fn default_scraping_interval() -> u64 { 6 }
fn default_max_jobs() -> u32 { 100 }

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();
        let config = envy::from_env::<Config>()?;
        Ok(config)
    }
}
