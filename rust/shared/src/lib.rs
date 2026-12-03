//! JS bindings for `src/lib/tunnel/shared/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod utf16;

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

/// `resolveDns`.
#[napi(js_name = "resolveDns")]
pub async fn resolve_dns(hostname: String, timeout_ms: String) -> napi::Result<String> {
    run_async(async move {
        let hostname = crate::js::from_json(&hostname)?;
        let timeout_ms = crate::js::from_json(&timeout_ms)?;
        let out = port::resolve_dns(hostname, timeout_ms).await?;
        crate::js::to_json(&out)
    })
    .await
}

/// `checkInternet`.
#[napi(js_name = "checkInternet")]
pub fn check_internet() -> napi::Result<String> {
    run(move || {
        let out = port::check_internet()?;
        crate::js::to_json(&out)
    })
}

/// `loadState`.
#[napi(js_name = "loadState")]
pub fn load_state() -> napi::Result<String> {
    run(move || {
        let out = port::load_state()?;
        crate::js::to_json(&out)
    })
}
