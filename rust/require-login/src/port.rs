//! Pure core of `src/app/api/settings/require-login/route.js`:
//! settings-derived response shaping (`route.js:7-11`) and the
//! catch fallback (`route.js:13`). The `getSettings()` DB read
//! stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// GET success shaping (`route.js:7-11`): `requireLogin` and
/// `tunnelDashboardAccess` default true (`!== false`); URLs fall
/// back to `""` via JS `||`.
pub fn shape_require_login(settings: &Value) -> Value {
    let require_login = settings.get("requireLogin") != Some(&Value::Bool(false));
    let tunnel_access =
        settings.get("tunnelDashboardAccess") != Some(&Value::Bool(false));
    let tunnel_url = settings
        .get("tunnelUrl")
        .filter(|v| !matches!(v, Value::Null | Value::Bool(false)))
        .cloned()
        .unwrap_or_else(|| Value::String(String::new()));
    let tailscale_url = settings
        .get("tailscaleUrl")
        .filter(|v| !matches!(v, Value::Null | Value::Bool(false)))
        .cloned()
        .unwrap_or_else(|| Value::String(String::new()));
    json!({
        "requireLogin": require_login,
        "tunnelDashboardAccess": tunnel_access,
        "tunnelUrl": tunnel_url,
        "tailscaleUrl": tailscale_url,
    })
}

/// GET catch fallback (`route.js:13`): always
/// `{ requireLogin: true }` with status 200.
pub fn shape_require_login_fallback() -> Value {
    json!({"requireLogin": true})
}
