//! JS bindings for `open-sse/executors/chatgptWebTools.js`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

// The bridged crate name keeps the JS file's camelCase (`chatgptWebTools`).
#![allow(non_snake_case)]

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

/// `buildToolModeResponse`.
#[napi(js_name = "buildToolModeResponse")]
pub async fn build_tool_mode_response(
    buffered_json: String,
    requested_tools: String,
    stream: String,
    meta: String,
) -> napi::Result<String> {
    run_async(async move {
        let buffered_json = crate::js::from_json(&buffered_json)?;
        let requested_tools = crate::js::from_json(&requested_tools)?;
        let stream = crate::js::from_json(&stream)?;
        let meta = crate::js::from_json(&meta)?;
        let out =
            port::build_tool_mode_response(buffered_json, requested_tools, stream, meta).await?;
        crate::js::to_json(&out)
    })
    .await
}
