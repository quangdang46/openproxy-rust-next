//! JS bindings for `src/lib/tunnel/cloudflare/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod port;
fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

#[allow(dead_code)]
async fn run_async<T>(f: impl std::future::Future<Output = Result<T, String>>) -> napi::Result<T> {
    use futures::FutureExt as _;
    match std::panic::AssertUnwindSafe(f).catch_unwind().await {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `getDownloadStatus`.
#[napi(js_name = "getDownloadStatus")]
pub fn get_download_status() -> napi::Result<String> {
    run(move || {
        let out = port::get_download_status()?;
        js_bridge::js::to_json(&out)
    })
}

/// `ensureCloudflared`.
#[napi(js_name = "ensureCloudflared")]
pub async fn ensure_cloudflared() -> napi::Result<String> {
    run_async(async move {
        let out = port::ensure_cloudflared().await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `spawnCloudflared`.
#[napi(js_name = "spawnCloudflared")]
pub async fn spawn_cloudflared(_tunnel_token: String) -> napi::Result<String> {
    run_async(async move {
        let _tunnel_token = js_bridge::js::from_json(&_tunnel_token)?;
        let out = port::spawn_cloudflared(_tunnel_token).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `isCloudflaredRunning`.
#[napi(js_name = "isCloudflaredRunning")]
pub fn is_cloudflared_running() -> napi::Result<String> {
    run(move || {
        let out = port::is_cloudflared_running()?;
        js_bridge::js::to_json(&out)
    })
}

/// `probeUrlAlive`.
#[napi(js_name = "probeUrlAlive")]
pub async fn probe_url_alive(url: String) -> napi::Result<String> {
    run_async(async move {
        let url = js_bridge::js::from_json(&url)?;
        let out = port::probe_url_alive(url).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `waitForHealth`.
#[napi(js_name = "waitForHealth")]
pub async fn wait_for_health(_url: String, _cancel_token: String) -> napi::Result<String> {
    run_async(async move {
        let _url = js_bridge::js::from_json(&_url)?;
        let _cancel_token = js_bridge::js::from_json(&_cancel_token)?;
        let out = port::wait_for_health(_url, _cancel_token).await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `getTunnelService`.
#[napi(js_name = "getTunnelService")]
pub fn get_tunnel_service() -> napi::Result<String> {
    run(move || {
        let out = port::get_tunnel_service()?;
        js_bridge::js::to_json(&out)
    })
}

/// `isTunnelManuallyDisabled`.
#[napi(js_name = "isTunnelManuallyDisabled")]
pub fn is_tunnel_manually_disabled() -> napi::Result<String> {
    run(move || {
        let out = port::is_tunnel_manually_disabled()?;
        js_bridge::js::to_json(&out)
    })
}

/// `isTunnelReconnecting`.
#[napi(js_name = "isTunnelReconnecting")]
pub fn is_tunnel_reconnecting() -> napi::Result<String> {
    run(move || {
        let out = port::is_tunnel_reconnecting()?;
        js_bridge::js::to_json(&out)
    })
}

/// `getTunnelStatus`.
#[napi(js_name = "getTunnelStatus")]
pub async fn get_tunnel_status() -> napi::Result<String> {
    run_async(async move {
        let out = port::get_tunnel_status().await?;
        js_bridge::js::to_json(&out)
    })
    .await
}

/// `loadPid`.
#[napi(js_name = "loadPid")]
pub fn load_pid() -> napi::Result<String> {
    run(move || {
        let out = port::load_pid()?;
        js_bridge::js::to_json(&out)
    })
}

/// `clearPid`.
#[napi(js_name = "clearPid")]
pub fn clear_pid(expected_pid: String) -> napi::Result<String> {
    run(move || {
        let expected_pid = js_bridge::js::from_json(&expected_pid)?;
        let out = port::clear_pid(expected_pid)?;
        js_bridge::js::to_json(&out)
    })
}
