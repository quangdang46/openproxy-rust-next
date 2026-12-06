//! Pure core ported from `src/sse/handlers/stt.js`
//! (`resolveCustomModelTransport`'s lookup rule); the DB read and
//! the STT handlers (multipart/network IO) stay JS.

#![forbid(unsafe_code)]

use serde_json::Value;

/// First custom model with `type === "stt"`, matching
/// `providerAlias`/`id`, and a non-blank string `transport` →
/// trimmed transport; else `null` (`stt.js:28`).
pub fn resolve_custom_model_transport(custom_models: &[Value], provider: &str, model: &str) -> Option<String> {
    custom_models.iter().find_map(|c| {
        if c.get("type").and_then(Value::as_str) != Some("stt")
            || c.get("providerAlias").and_then(Value::as_str) != Some(provider)
            || c.get("id").and_then(Value::as_str) != Some(model)
        {
            return None;
        }
        let transport = c.get("transport").and_then(Value::as_str)?;
        let trimmed = transport.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST audio transcription handler (multipart/network IO) stays JS".to_string())
}
