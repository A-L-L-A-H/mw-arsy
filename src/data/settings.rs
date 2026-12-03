use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Upstream {
    pub name: String,
    pub base_url: String,
    pub api_key: String,
    #[serde(default)]
    pub models: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub fallback_cooldown_secs: u64,
    #[serde(default)]
    pub upstreams: Vec<Upstream>,
}

impl Settings {
    pub fn from_context(ctx: &loco_rs::app::AppContext) -> loco_rs::Result<Self> {
        ctx.config.settings::<Self>()
    }
}
