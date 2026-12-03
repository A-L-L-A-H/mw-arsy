use loco_rs::prelude::*;

#[debug_handler]
async fn health() -> Result<Response> {
    format::json(serde_json::json!({"status":"ok","name":"mw-arsy"}))
}

pub fn routes() -> Routes {
    Routes::new().add("/health", get(health))
}
