//! Pure cores ported from `src/lib/tunnel/tailscale/*`
//! (`config.js` health constants, `funnel status --json` ->
//! running verdict, install error/success shaping); all exec /
//! daemon / funnel IO stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `HEALTH_CHECK` (`config.js:2-8`).
pub const HEALTH_INTERVAL_MS: i64 = 2000;
pub const HEALTH_TIMEOUT_MS: i64 = 180_000;
pub const HEALTH_ENABLE_TIMEOUT_MS: i64 = 20_000;
pub const HEALTH_FETCH_TIMEOUT_MS: i64 = 8000;
pub const HEALTH_DNS_TIMEOUT_MS: i64 = 3000;

/// `funnel status --json` -> running (`tailscale.js:165-172`):
/// any `AllowFunnel` key; parse failure → false.
pub fn funnel_running(stdout: &str) -> bool {
    match serde_json::from_str::<Value>(stdout) {
        Ok(v) => v.get("AllowFunnel").and_then(Value::as_object).is_some_and(|o| !o.is_empty()),
        Err(_) => false,
    }
}

/// Install-route SSE framing (`tailscale-install/route.js:44`):
/// `event: {event}\ndata: {json}\n\n`.
pub fn sse_frame(event: &str, data: &Value) -> String {
    format!("event: {event}\ndata: {}\n\n", serde_json::to_string(data).unwrap_or_else(|_| "null".to_string()))
}

/// Install error mapping (`tailscale-install/route.js:56-60`):
/// incorrect-password messages collapse to `"Wrong sudo password"`.
pub fn install_error_message(message: &str) -> String {
    if message.contains("incorrect password") || message.contains("Sorry") {
        "Wrong sudo password".to_string()
    } else {
        message.to_string()
    }
}

/// Missing-sudo rejection (`tailscale-install/route.js:22-27`).
pub fn sudo_required_body() -> (u16, Value) {
    (400, json!({"error": "Sudo password is required"}))
}

/// Install-done event data (`tailscale-install/route.js:52`).
pub fn install_done_data(auth_url: Option<&str>) -> Value {
    json!({"success": true, "authUrl": auth_url.map(|u| json!(u)).unwrap_or(Value::Null)})
}

/// Probe/config IO surface — stays JS (signatures preserved).
pub async fn probe_url_alive(url: Value) -> Result<Value, String> {
    let _ = &url;
    Err("js_only: probeUrlAlive stays in JS (network IO)".to_string())
}
pub async fn wait_for_health(arg: Value) -> Result<Value, String> {
    let _ = &arg;
    Err("js_only: waitForHealth stays in JS (polling IO)".to_string())
}
pub fn get_tailscale_service() -> Result<Value, String> {
    Err("js_only: getTailscaleService stays in JS".to_string())
}
pub fn is_tailscale_reconnecting() -> Result<Value, String> {
    Err("js_only: isTailscaleReconnecting stays in JS".to_string())
}
pub async fn disable_tailscale(stdout: &mut String) -> Result<Value, String> {
    let _ = stdout;
    Err("js_only: disableTailscale stays in JS (exec IO)".to_string())
}
pub async fn get_tailscale_status() -> Result<Value, String> {
    Err("js_only: getTailscaleStatus stays in JS (exec IO)".to_string())
}
pub fn is_tailscale_installed() -> Result<Value, String> {
    Err("js_only: isTailscaleInstalled stays in JS (fs probe)".to_string())
}
pub fn is_system_daemon_running() -> Result<Value, String> {
    Err("js_only: isSystemDaemonRunning stays in JS (exec IO)".to_string())
}
pub fn get_tailscale_funnel_url(port: Value) -> Result<Value, String> {
    let _ = &port;
    Err("js_only: getTailscaleFunnelUrl stays in JS (state IO)".to_string())
}
pub async fn install_tailscale(arg: Value) -> Result<Value, String> {
    let _ = &arg;
    Err("js_only: installTailscale stays in JS (exec IO)".to_string())
}
pub fn is_daemon_alive() -> Result<Value, String> {
    Err("js_only: isDaemonAlive stays in JS (exec IO)".to_string())
}
pub async fn start_daemon_with_password(arg: Value) -> Result<Value, String> {
    let _ = &arg;
    Err("js_only: startDaemonWithPassword stays in JS (exec IO)".to_string())
}
pub async fn start_funnel(arg: Value) -> Result<Value, String> {
    let _ = &arg;
    Err("js_only: startFunnel stays in JS (exec IO)".to_string())
}
