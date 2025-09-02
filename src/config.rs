use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub channel_secret: String,
    pub channel_access_token: String,
    pub port: u16,
    pub admin_api_key: Option<String>,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        // Load .env in local development; ignore if not present
        let _ = dotenvy::dotenv();

        let channel_secret = env::var("LINE_CHANNEL_SECRET")
            .map_err(|_| anyhow::anyhow!("missing env LINE_CHANNEL_SECRET"))?;
        let channel_access_token = env::var("LINE_CHANNEL_ACCESS_TOKEN")
            .map_err(|_| anyhow::anyhow!("missing env LINE_CHANNEL_ACCESS_TOKEN"))?;
        let port = env::var("PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(3000);
        let admin_api_key = env::var("ADMIN_API_KEY").ok();

        Ok(Self {
            channel_secret,
            channel_access_token,
            port,
            admin_api_key,
        })
    }
}
