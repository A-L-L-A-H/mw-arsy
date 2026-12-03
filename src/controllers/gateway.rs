use axum::http::HeaderMap;
use loco_rs::prelude::*;
use serde_json::json;

use crate::data::settings::{Settings, Upstream};

#[debug_handler]
async fn health() -> Result<Response> {
    format::json(json!({"status":"ok","name":"mw-arsy"}))
}

#[debug_handler]
async fn models(State(ctx): State<AppContext>) -> Result<Response> {
    let s = Settings::from_context(&ctx)?;
    let mut data = Vec::new();
    for u in &s.upstreams {
        for m in &u.models {
            if m != "*" {
                data.push(json!({"id": m, "object": "model", "owned_by": u.name}));
            }
        }
    }
    format::json(json!({"object":"list","data":data}))
}

#[debug_handler]
async fn chat(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> Result<Response> {
    let s = Settings::from_context(&ctx)?;
    if !s.api_key.is_empty() {
        let auth = headers
            .get("authorization")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("");
        if auth != format!("Bearer {}", s.api_key) {
            return unauthorized("bad token");
        }
    }
    let model = body.get("model").and_then(|v| v.as_str()).unwrap_or("");
    let mut candidates: Vec<&Upstream> = s
        .upstreams
        .iter()
        .filter(|u| u.models.iter().any(|m| m == model || m == "*"))
        .collect();
    if candidates.is_empty() {
        candidates = s.upstreams.iter().collect();
    }
    let client = reqwest::Client::new();
    let mut last_err = String::from("no upstream configured");
    for u in candidates {
        let url = format!("{}/chat/completions", u.base_url.trim_end_matches('/'));
        match client
            .post(&url)
            .bearer_auth(&u.api_key)
            .json(&body)
            .send()
            .await
        {
            Ok(r) if r.status().is_success() => {
                let v: serde_json::Value =
                    r.json().await.map_err(|e| Error::string(&e.to_string()))?;
                return format::json(v);
            }
            Ok(r) => {
                last_err = format!("{}: {}", u.name, r.status());
            }
            Err(e) => {
                last_err = format!("{}: {}", u.name, e);
            }
        }
    }
    bad_request(last_err)
}

pub fn routes() -> Routes {
    Routes::new()
        .add("/health", get(health))
        .add("/v1/models", get(models))
        .add("/v1/chat/completions", post(chat))
}
