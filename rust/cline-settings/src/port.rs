//! Pure helpers ported from
//! `src/app/api/cli-tools/cline-settings/route.js`; GET/POST/DELETE
//! handlers (fs/exec/NextResponse IO) stay JS (`js_only` Err stubs).

#![forbid(unsafe_code)]

use serde_json::Value;

/// `has9RouterConfig(globalState)` (`route.js:47`) — openai provider
/// in act/plan mode whose base URL looks local/9router.
pub fn has_9_router_config(global_state: &Value) -> bool {
    if matches!(global_state, Value::Null) {
        return false;
    }
    let is_open_ai = global_state.get("actModeApiProvider")
        == Some(&Value::String("openai".into()))
        || global_state.get("planModeApiProvider")
            == Some(&Value::String("openai".into()));
    let base_url = global_state
        .get("openAiBaseUrl")
        .and_then(Value::as_str)
        .unwrap_or_default();
    is_open_ai
        && (base_url.contains("localhost")
            || base_url.contains("127.0.0.1")
            || base_url.contains("9router"))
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
