//! Pure helpers ported from
//! `src/app/api/cli-tools/openclaw-settings/route.js` (`:15,60`);
//! GET/POST/DELETE handlers (fs/exec IO) stay JS (`js_only` stubs).

#![forbid(unsafe_code)]

use serde_json::Value;

/// `resolveAgentModel(m)` — string passes through; object yields
/// `primary ?? ""`; anything else yields `""`.
pub fn resolve_agent_model(m: &Value) -> String {
    if let Some(s) = m.as_str() {
        return s.to_string();
    }
    if m.is_object() {
        return m
            .get("primary")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
    }
    String::new()
}

/// `has9RouterConfig(settings)` — `models.providers["9router"]`
/// truthy.
pub fn has_9_router_config(settings: &Value) -> bool {
    settings
        .get("models")
        .and_then(|m| m.get("providers"))
        .and_then(|p| p.get("9router"))
        .is_some_and(|v| match v {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
            Value::String(s) => !s.is_empty(),
            _ => true,
        })
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (fs/exec IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (fs/exec IO) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete() -> Result<Value, String> {
    Err("js_only: DELETE route handler (fs IO) stays JS".to_string())
}
