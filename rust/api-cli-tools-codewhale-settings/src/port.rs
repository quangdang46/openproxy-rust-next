//! Pure helpers ported from
//! `src/app/api/cli-tools/codewhale-settings/route.js`; route
//! handlers (fs/exec/NextResponse) stay JS.

#![forbid(unsafe_code)]

/// `has9RouterConfig(content)` (`route.js:33`) — falsy content ->
/// false; else contains the managed-by marker or the local port.
pub fn has_9_router_config(content: &str) -> bool {
    if content.is_empty() {
        return false;
    }
    content.contains("managed by 9Router") || content.contains("localhost:20128")
}

/// Base-URL `/v1` normalisation from the POST handler (`route.js:97`).
pub fn normalize_base_url_v1(base_url: &str) -> String {
    if base_url.ends_with("/v1") {
        base_url.to_string()
    } else {
        format!("{base_url}/v1")
    }
}

/// GET handler — fs/exec/NextResponse IO; stays JS.
pub async fn get() -> Result<serde_json::Value, String> {
    Err("js_only: GET route handler (fs/exec IO) stays JS".to_string())
}

/// POST handler — fs/exec/NextResponse IO; stays JS.
pub async fn post(request: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (fs/exec IO) stays JS".to_string())
}

/// DELETE handler — fs IO; stays JS.
pub async fn delete() -> Result<serde_json::Value, String> {
    Err("js_only: DELETE route handler (fs IO) stays JS".to_string())
}
