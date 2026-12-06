//! Pure helpers ported from `src/app/api/models/custom/route.js`
//! (`sanitizeCaps`, `sanitizeTransport`); GET/POST/DELETE handlers
//! (DB IO) stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `CAPACITY_META` keys (`shared/constants/models.js:46`).
pub const CAPACITY_KEYS: &[&str] = &["vision", "reasoning"];

/// `STT_TRANSPORT_META` keys (`shared/constants/models.js:58`).
pub const STT_TRANSPORTS: &[&str] = &["gemini-live"];

/// `sanitizeCaps(caps)` (`route.js:8`): boolean whitelist over
/// `CAPACITY_META` keys; `null` when caps is not an object or no
/// whitelisted boolean survives.
pub fn sanitize_caps(caps: &Value) -> Value {
    let Some(obj) = caps.as_object() else {
        return Value::Null;
    };
    let mut clean = serde_json::Map::new();
    for key in CAPACITY_KEYS {
        if let Some(Value::Bool(b)) = obj.get(*key) {
            clean.insert((*key).to_string(), Value::Bool(*b));
        }
    }
    if clean.is_empty() {
        Value::Null
    } else {
        Value::Object(clean)
    }
}

/// `sanitizeTransport(transport, type)` (`route.js:23`): only
/// `type === "stt"` with a whitelisted transport survives, trimmed.
pub fn sanitize_transport(transport: &Value, ty: &str) -> Value {
    if ty != "stt" {
        return Value::Null;
    }
    let Some(s) = transport.as_str() else {
        return Value::Null;
    };
    if STT_TRANSPORTS.contains(&s) {
        json!(s.trim())
    } else {
        Value::Null
    }
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (DB IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (DB IO) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete() -> Result<Value, String> {
    Err("js_only: DELETE route handler (DB IO) stays JS".to_string())
}
