//! The Rust port of `src/lib/tunnel/cloudflare/`.
//!
//! Every export stays JS-side (`js_only` in rust-anything.json`): the module
//! spawns/kills the `cloudflared` binary, does HTTPS downloads, DNS+fetch
//! health probes, reads/writes the tunnel pid + state files, and keeps
//! module-level mutable state (`dlState`, `cloudflaredProcess`,
//! `unexpectedExitHandler`, `svc`). None of that crosses the bridge. The
//! bindings below exist only so the generated `lib.rs` compiles;
//! `index.cjs` re-exports the JS originals.

#![forbid(unsafe_code)]













/// Port of `getDownloadStatus` (`src/lib/tunnel/cloudflare/cloudflared.js:59`).
pub fn get_download_status() -> Result<serde_json::Value, String> {
    unimplemented!("port `getDownloadStatus` from src/lib/tunnel/cloudflare/cloudflared.js")
}
/// Port of `ensureCloudflared` (`src/lib/tunnel/cloudflare/cloudflared.js:139`).
pub async fn ensure_cloudflared() -> Result<serde_json::Value, String> {
    unimplemented!("port `ensureCloudflared` from src/lib/tunnel/cloudflare/cloudflared.js")
}
/// Port of `spawnCloudflared` (`src/lib/tunnel/cloudflare/cloudflared.js:195`).
pub async fn spawn_cloudflared(
    tunnel_token: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = &tunnel_token;
    unimplemented!("port `spawnCloudflared` from src/lib/tunnel/cloudflare/cloudflared.js")
}
/// Port of `isCloudflaredRunning` (`src/lib/tunnel/cloudflare/cloudflared.js:440`).
pub fn is_cloudflared_running() -> Result<serde_json::Value, String> {
    unimplemented!("port `isCloudflaredRunning` from src/lib/tunnel/cloudflare/cloudflared.js")
}
/// Port of `probeUrlAlive` (`src/lib/tunnel/cloudflare/healthCheck.js:4`).
pub async fn probe_url_alive(url: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &url;
    unimplemented!("port `probeUrlAlive` from src/lib/tunnel/cloudflare/healthCheck.js")
}
/// Port of `waitForHealth` (`src/lib/tunnel/cloudflare/healthCheck.js:21`).
pub async fn wait_for_health(
    url: serde_json::Value,
    cancel_token: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (&url, &cancel_token);
    unimplemented!("port `waitForHealth` from src/lib/tunnel/cloudflare/healthCheck.js")
}
/// Port of `getTunnelService` (`src/lib/tunnel/cloudflare/manager.js:15`).
pub fn get_tunnel_service() -> Result<serde_json::Value, String> {
    unimplemented!("port `getTunnelService` from src/lib/tunnel/cloudflare/manager.js")
}
/// Port of `isTunnelManuallyDisabled` (`src/lib/tunnel/cloudflare/manager.js:16`).
pub fn is_tunnel_manually_disabled() -> Result<serde_json::Value, String> {
    unimplemented!("port `isTunnelManuallyDisabled` from src/lib/tunnel/cloudflare/manager.js")
}
/// Port of `isTunnelReconnecting` (`src/lib/tunnel/cloudflare/manager.js:17`).
pub fn is_tunnel_reconnecting() -> Result<serde_json::Value, String> {
    unimplemented!("port `isTunnelReconnecting` from src/lib/tunnel/cloudflare/manager.js")
}
/// Port of `getTunnelStatus` (`src/lib/tunnel/cloudflare/manager.js:132`).
pub async fn get_tunnel_status() -> Result<serde_json::Value, String> {
    unimplemented!("port `getTunnelStatus` from src/lib/tunnel/cloudflare/manager.js")
}
/// Port of `loadPid` (`src/lib/tunnel/cloudflare/pid.js:12`).
pub fn load_pid() -> Result<serde_json::Value, String> {
    unimplemented!("port `loadPid` from src/lib/tunnel/cloudflare/pid.js")
}
/// Port of `clearPid` (`src/lib/tunnel/cloudflare/pid.js:19`).
pub fn clear_pid(expected_pid: Option<serde_json::Value>) -> Result<serde_json::Value, String> {
    let _ = &expected_pid;
    unimplemented!("port `clearPid` from src/lib/tunnel/cloudflare/pid.js")
}
