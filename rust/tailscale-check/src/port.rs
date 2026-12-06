//! Pure cores ported from
//! `src/app/api/tunnel/tailscale-check/route.js` (probe constants
//! + GET response shaping); exec probes and password-cache reads
//! stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `PROBE_TIMEOUT_MS` (`route.js:10`).
pub const PROBE_TIMEOUT_MS: i64 = 1500;

/// GET response body (`route.js:50`): `daemonRunning` is the OR
/// of the two daemon probes; `loggedIn` only when running.
pub fn status_body(
    installed: bool,
    brew_available: bool,
    custom_daemon_running: bool,
    system_daemon_running: bool,
    logged_in_probe: bool,
    platform: &str,
    has_cached_password: bool,
) -> Value {
    let daemon_running = custom_daemon_running || system_daemon_running;
    json!({
        "installed": installed,
        "loggedIn": daemon_running && logged_in_probe,
        "platform": platform,
        "brewAvailable": brew_available,
        "daemonRunning": daemon_running,
        "customDaemonRunning": custom_daemon_running,
        "systemDaemonRunning": system_daemon_running,
        "hasCachedPassword": has_cached_password,
    })
}

/// Catch body (`route.js:52`).
pub fn error_body(message: &str) -> (u16, Value) {
    (500, json!({"error": message}))
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (probe IO) stays JS".to_string())
}
