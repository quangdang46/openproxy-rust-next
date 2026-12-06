//! JS bindings for `js/9router/open-sse/translator/response/kiro-to-claude.js`: generated from the signatures in `port.rs` by rust-anything.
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

/// `kiroToClaudeResponse`.
#[napi(js_name = "kiroToClaudeResponse")]
pub fn kiro_to_claude_response(
    chunk: String,
    state: String,
    entropy: String,
) -> napi::Result<String> {
    run(move || {
        let chunk = js_bridge::js::from_json(&chunk)?;
        let state = js_bridge::js::from_json(&state)?;
        let entropy = js_bridge::js::from_json(&entropy)?;
        let out = port::kiro_to_claude_response(chunk, state, entropy)?;
        js_bridge::js::to_json(&out)
    })
}

/// `kiroToClaudeNonStreaming`.
#[napi(js_name = "kiroToClaudeNonStreaming")]
pub fn kiro_to_claude_non_streaming(data: String, entropy: String) -> napi::Result<String> {
    run(move || {
        let data = js_bridge::js::from_json(&data)?;
        let entropy = js_bridge::js::from_json(&entropy)?;
        let out = port::kiro_to_claude_non_streaming(data, entropy)?;
        js_bridge::js::to_json(&out)
    })
}
