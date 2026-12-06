//! Pure helper ported from `src/app/api/v1/models/info/route.js`
//! (`buildInfo`, `KIND_ENDPOINT`, `TTS_VOICES_API`); OPTIONS/GET
//! handlers stay JS. `lookup` reads the
//! `PROVIDER_MODELS`/`AI_PROVIDERS` tables, which stay JS-side.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `KIND_ENDPOINT` (`route.js:6`).
pub fn kind_endpoint(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "llm" | "imageToText" => "/v1/chat/completions",
        "image" => "/v1/images/generations",
        "tts" => "/v1/audio/speech",
        "stt" => "/v1/audio/transcriptions",
        "embedding" => "/v1/embeddings",
        "webSearch" => "/v1/search",
        "webFetch" => "/v1/fetch",
        _ => return None,
    })
}

/// `TTS_VOICES_API` (`route.js:16`).
pub fn tts_voices_api(provider_id: &str) -> bool {
    matches!(provider_id, "elevenlabs" | "edge-tts" | "deepgram" | "inworld" | "local-device")
}

/// `buildInfo({alias, providerId, model, kind, providerInfo})`
/// (`route.js:18`). Optional model fields are copied only when
/// truthy, matching the JS guards.
pub fn build_info(alias: &str, provider_id: &str, model: &Value, kind: &str, provider_info: Option<&Value>) -> Value {
    let model_id = model.get("id").and_then(Value::as_str).unwrap_or_default();
    let name_field = model.get("name").and_then(Value::as_str).filter(|s| !s.is_empty());
    let mut out = json!({
        "id": format!("{alias}/{model_id}"),
        "name": name_field.unwrap_or(model_id),
        "kind": kind,
        "owned_by": alias,
        "endpoint": kind_endpoint(kind),
    });
    for key in ["params", "capabilities", "options", "dimensions", "contextWindow"] {
        if let Some(v) = model.get(key) {
            if !matches!(v, Value::Null | Value::Bool(false)) {
                out[key] = v.clone();
            }
        }
    }
    if kind == "tts" && tts_voices_api(provider_id) {
        out["voicesUrl"] = json!(format!("/v1/audio/voices?provider={provider_id}"));
    }
    if kind == "webSearch" {
        if let Some(cfg) = provider_info.and_then(|p| p.get("searchConfig")) {
            if let Some(v) = cfg.get("searchTypes") {
                out["searchTypes"] = v.clone();
            }
            if let Some(v) = cfg.get("maxMaxResults") {
                if !matches!(v, Value::Null | Value::Bool(false)) {
                    out["maxResults"] = v.clone();
                }
            }
            if let Some(v) = cfg.get("requiredOptions") {
                out["required"] = v.clone();
            }
        }
    }
    out
}

/// OPTIONS handler — stays JS.
pub async fn options() -> Result<Value, String> {
    Err("js_only: OPTIONS route handler stays JS".to_string())
}

/// GET handler — stays JS.
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler stays JS".to_string())
}
