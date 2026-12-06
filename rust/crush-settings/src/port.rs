//! Pure helpers ported from
//! `src/app/api/cli-tools/crush-settings/route.js` (`:36`);
//! GET/POST/DELETE handlers (fs/exec IO) stay JS (`js_only` stubs).

#![forbid(unsafe_code)]

use serde_json::Value;

/// `has9RouterConfig(settings)` (`base_url` spelling).
pub fn has_9_router_config(settings: &Value) -> bool {
    let Some(providers) = settings.get("providers").and_then(Value::as_object) else {
        return false;
    };
    if let Some(p) = providers.get("9router") {
        if p.get("base_url")
            .and_then(Value::as_str)
            .is_some_and(|u| !u.is_empty())
        {
            return true;
        }
    }
    providers.values().any(|prov| {
        prov.get("base_url")
            .and_then(Value::as_str)
            .is_some_and(|u| !u.is_empty() && u.contains("20128"))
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
