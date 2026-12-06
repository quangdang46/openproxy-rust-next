//! JS bindings for `open-sse/executors/opencode.js`: generated from the signatures in `port.rs` by rust-anything.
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

/// `generateSessionId`.
#[napi(js_name = "generateSessionId")]
pub fn generate_session_id(timestamp: String) -> napi::Result<String> {
    run(move || {
        let timestamp = js_bridge::js::from_json(&timestamp)?;
        let out = port::generate_session_id(timestamp)?;
        js_bridge::js::to_json(&out)
    })
}

/// `translateSessionId`.
#[napi(js_name = "translateSessionId")]
pub fn translate_session_id(
    session_id: String,
    client_tool: Option<String>,
) -> napi::Result<String> {
    run(move || {
        let session_id = js_bridge::js::from_json(&session_id)?;
        let out = port::translate_session_id(session_id, client_tool)?;
        js_bridge::js::to_json(&out)
    })
}

/// `stableSessionId`.
#[napi(js_name = "stableSessionId")]
pub fn stable_session_id(credentials: String) -> napi::Result<String> {
    run(move || {
        let credentials = js_bridge::js::from_json(&credentials)?;
        let out = port::stable_session_id(credentials)?;
        js_bridge::js::to_json(&out)
    })
}

/// `forgetOpencodeSession`.
#[napi(js_name = "forgetOpencodeSession")]
pub fn forget_opencode_session(session_id: String) -> napi::Result<String> {
    run(move || {
        let session_id = js_bridge::js::from_json(&session_id)?;
        let out = port::forget_opencode_session(session_id)?;
        js_bridge::js::to_json(&out)
    })
}
