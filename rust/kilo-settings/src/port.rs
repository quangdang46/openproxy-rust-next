//! Pure helpers ported from
//! `src/app/api/cli-tools/kilo-settings/route.js`; GET/POST/DELETE
//! handlers (fs/exec/NextResponse IO) stay JS (`js_only` Err stubs).

#![forbid(unsafe_code)]

use serde_json::Value;

/// `has9RouterConfig(auth)` (`route.js:47`) — `openai-compatible`
/// or `9router` entry whose baseUrl/baseURL looks local/9router.
pub fn has_9_router_config(auth: &Value) -> bool {
    if matches!(auth, Value::Null) {
        return false;
    }
    let Some(entry) = auth.get("openai-compatible").or_else(|| auth.get("9router")) else {
        return false;
    };
    let base_url = entry
        .get("baseUrl")
        .or_else(|| entry.get("baseURL"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    base_url.contains("localhost")
        || base_url.contains("127.0.0.1")
        || base_url.contains("9router")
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
