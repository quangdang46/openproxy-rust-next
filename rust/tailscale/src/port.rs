//! The Rust port of `src/lib/tunnel/tailscale/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.
//!
//! Every export in this unit is `js_only` (see rust-anything.json): the unit
//! is child_process/fs/socket/SQLite/fetch/timer-bound Tailscale daemon
//! management — none of it crosses the JSON-value bridge (ADR-0003, same
//! precedent as `rust/tailscale-check`). The `unimplemented!` stubs exist
//! only so the generated bindings compile; `enable` rewires the JS
//! originals.

#![forbid(unsafe_code)]

/// Port of `probeUrlAlive` (`src/lib/tunnel/tailscale/healthCheck.js:4`).
pub async fn probe_url_alive(url: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &url;
    unimplemented!("port `probeUrlAlive` from src/lib/tunnel/tailscale/healthCheck.js")
}

/// Port of `waitForHealth` (`src/lib/tunnel/tailscale/healthCheck.js:21`).
pub async fn wait_for_health(
    url: serde_json::Value,
    cancel_token: Option<serde_json::Value>,
    arg2: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (&url, &cancel_token, &arg2);
    unimplemented!("port `waitForHealth` from src/lib/tunnel/tailscale/healthCheck.js")
}

/// Port of `getTailscaleService` (`src/lib/tunnel/tailscale/manager.js:17`).
pub fn get_tailscale_service() -> Result<serde_json::Value, String> {
    unimplemented!("port `getTailscaleService` from src/lib/tunnel/tailscale/manager.js")
}

/// Port of `isTailscaleReconnecting` (`src/lib/tunnel/tailscale/manager.js:18`).
pub fn is_tailscale_reconnecting() -> Result<serde_json::Value, String> {
    unimplemented!("port `isTailscaleReconnecting` from src/lib/tunnel/tailscale/manager.js")
}

/// Port of `disableTailscale` (`src/lib/tunnel/tailscale/manager.js:108`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn disable_tailscale(stdout: &mut String) -> Result<serde_json::Value, String> {
    let _ = &stdout;
    unimplemented!("port `disableTailscale` from src/lib/tunnel/tailscale/manager.js")
}

/// Port of `getTailscaleStatus` (`src/lib/tunnel/tailscale/manager.js:116`).
pub async fn get_tailscale_status() -> Result<serde_json::Value, String> {
    unimplemented!("port `getTailscaleStatus` from src/lib/tunnel/tailscale/manager.js")
}

/// Port of `isTailscaleInstalled` (`src/lib/tunnel/tailscale/tailscale.js:86`).
pub fn is_tailscale_installed() -> Result<serde_json::Value, String> {
    unimplemented!("port `isTailscaleInstalled` from src/lib/tunnel/tailscale/tailscale.js")
}

/// Port of `isSystemDaemonRunning` (`src/lib/tunnel/tailscale/tailscale.js:206`).
pub fn is_system_daemon_running() -> Result<serde_json::Value, String> {
    unimplemented!("port `isSystemDaemonRunning` from src/lib/tunnel/tailscale/tailscale.js")
}

/// Port of `getTailscaleFunnelUrl` (`src/lib/tunnel/tailscale/tailscale.js:259`).
pub fn get_tailscale_funnel_url(port: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &port;
    unimplemented!("port `getTailscaleFunnelUrl` from src/lib/tunnel/tailscale/tailscale.js")
}

/// Port of `installTailscale` (`src/lib/tunnel/tailscale/tailscale.js:273`).
pub async fn install_tailscale(
    sudo_password: serde_json::Value,
    hostname: serde_json::Value,
    on_progress: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&sudo_password, &hostname, &on_progress);
    unimplemented!("port `installTailscale` from src/lib/tunnel/tailscale/tailscale.js")
}

/// Port of `isDaemonAlive` (`src/lib/tunnel/tailscale/tailscale.js:523`).
pub fn is_daemon_alive() -> Result<serde_json::Value, String> {
    unimplemented!("port `isDaemonAlive` from src/lib/tunnel/tailscale/tailscale.js")
}

/// Port of `startDaemonWithPassword` (`src/lib/tunnel/tailscale/tailscale.js:533`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn start_daemon_with_password(
    sudo_password: serde_json::Value,
    stdout: &mut String,
) -> Result<(), String> {
    let _ = (&sudo_password, &stdout);
    unimplemented!("port `startDaemonWithPassword` from src/lib/tunnel/tailscale/tailscale.js")
}

/// Port of `startFunnel` (`src/lib/tunnel/tailscale/tailscale.js:741`).
///
/// The original prints: write what it prints to `stdout`, which the caller then prints. `record` keeps the arguments after each call and the output; `diff` compares both.
pub async fn start_funnel(
    port: serde_json::Value,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    let _ = (&port, &stdout);
    unimplemented!("port `startFunnel` from src/lib/tunnel/tailscale/tailscale.js")
}
