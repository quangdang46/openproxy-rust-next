//! Pure helpers ported from
//! `src/app/api/providers/test-batch/route.js` (`getAuthGroup`,
//! `isCompatibleProvider`); the POST handler (network IO) stays JS.
//! Provider-group tables are parameters (JS reads
//! `FREE_PROVIDERS`/`OAUTH_PROVIDERS`/`APIKEY_PROVIDERS`).

#![forbid(unsafe_code)]

use serde_json::Value;

/// `OPENAI_COMPATIBLE_PREFIX` (`providers.js:88`).
pub const OPENAI_COMPATIBLE_PREFIX: &str = "openai-compatible-";
/// `ANTHROPIC_COMPATIBLE_PREFIX` (`providers.js:89`).
pub const ANTHROPIC_COMPATIBLE_PREFIX: &str = "anthropic-compatible-";

/// `isCompatibleProvider(providerId)` (`route.js:35`).
pub fn is_compatible_provider(provider_id: &Value) -> bool {
    provider_id.as_str().is_some_and(|s| {
        s.starts_with(OPENAI_COMPATIBLE_PREFIX) || s.starts_with(ANTHROPIC_COMPATIBLE_PREFIX)
    })
}

/// `getAuthGroup(providerId, connection)` (`route.js:12`).
pub fn get_auth_group(
    provider_id: &Value,
    connection: Option<&Value>,
    free: &[&str],
    oauth: &[&str],
    apikey: &[&str],
) -> String {
    let pid = provider_id.as_str().unwrap_or_default();
    if let Some(conn) = connection {
        if let Some(at) = conn.get("authType").and_then(Value::as_str).filter(|s| !s.is_empty()) {
            if at == "oauth" {
                return if free.contains(&pid) { "free" } else { "oauth" }.to_string();
            }
            return at.to_string();
        }
    }
    if free.contains(&pid) {
        return "free".to_string();
    }
    if oauth.contains(&pid) {
        return "oauth".to_string();
    }
    if apikey.contains(&pid) {
        return "apikey".to_string();
    }
    if is_compatible_provider(provider_id) {
        return "compatible".to_string();
    }
    "apikey".to_string()
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (network IO) stays JS".to_string())
}
