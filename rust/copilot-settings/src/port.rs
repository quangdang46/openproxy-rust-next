//! Pure helpers ported from
//! `src/app/api/cli-tools/copilot-settings/route.js` (`:34,39`);
//! GET/POST/DELETE handlers (fs IO) stay JS (`js_only` Err stubs).

#![forbid(unsafe_code)]

use serde_json::Value;

/// `get9RouterEntry(config)` — first entry named `9Router`, or None.
pub fn get_9_router_entry(config: &Value) -> Option<Value> {
    let arr = config.as_array()?;
    arr.iter()
        .find(|e| e.get("name") == Some(&Value::String("9Router".into())))
        .cloned()
}

/// `has9RouterConfig(config)` — array contains a `9Router` entry.
pub fn has_9_router_config(config: &Value) -> bool {
    get_9_router_entry(config).is_some()
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (fs IO) stays JS".to_string())
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (fs IO) stays JS".to_string())
}

/// DELETE handler — IO; stays JS.
pub async fn delete() -> Result<Value, String> {
    Err("js_only: DELETE route handler (fs IO) stays JS".to_string())
}
