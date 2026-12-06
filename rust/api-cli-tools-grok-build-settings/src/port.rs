//! Pure helpers ported from
//! `src/app/api/cli-tools/grok-build-settings/route.js` (`:49-74`);
//! route handlers (fs/exec/NextResponse) stay JS.

#![forbid(unsafe_code)]

use serde_json::Value;

/// `has9RouterConfig(settings)` (`route.js:74`) —
/// `Boolean(settings?.model?.base_url)`.
pub fn has_9_router_config(settings: &Value) -> bool {
    settings
        .get("model")
        .and_then(|m| m.get("base_url"))
        .is_some_and(|v| {
            !v.is_null()
                && v.as_str().map(|s| !s.is_empty()).unwrap_or(true)
                && v.as_bool().unwrap_or(true)
        })
}

/// Explicit branch of `normalizeContextWindow` (`route.js:49`): a
/// finite positive `Number(value)` floors; anything else falls back
/// to the capability lookup (JS-side), represented here as `None`.
pub fn explicit_context_window(value: &Value) -> Option<i64> {
    let n = match value {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    }?;
    if n.is_finite() && n > 0.0 {
        Some(n.floor() as i64)
    } else {
        None
    }
}

/// GET handler — fs/exec/NextResponse IO; stays JS.
pub async fn get(stdout: &mut String) -> Result<Value, String> {
    let _ = &stdout;
    Err("js_only: GET route handler (fs/exec IO) stays JS".to_string())
}

/// POST handler — fs/exec/NextResponse IO; stays JS.
pub async fn post(request: Value, stdout: &mut String) -> Result<Value, String> {
    let _ = (&request, &stdout);
    Err("js_only: POST route handler (fs/exec IO) stays JS".to_string())
}

/// DELETE handler — fs IO; stays JS.
pub async fn delete(stdout: &mut String) -> Result<Value, String> {
    let _ = &stdout;
    Err("js_only: DELETE route handler (fs IO) stays JS".to_string())
}
