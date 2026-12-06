//! NAPI bindings for `the JS module`, preserved verbatim from the
//! rust-anything scaffold for the `napi-compat` transition feature.
//! Regenerate-era code — do not extend; scheduled for deletion with the
//! feature (see `Cargo.toml`).

use napi_derive::napi;

#[allow(unused_imports)]
use serde_json::Value;

use crate::port;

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

/// `openaiToClaudeRequest`.
#[napi(js_name = "openaiToClaudeRequest")]
pub fn openai_to_claude_request(
    model: String,
    body: String,
    stream: String,
    env: String,
) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let body = js_bridge::js::from_json(&body)?;
        let stream = js_bridge::js::from_json(&stream)?;
        let env = js_bridge::js::from_json(&env)?;
        let out = port::openai_to_claude_request(model, body, stream, env)?;
        js_bridge::js::to_json(&out)
    })
}

/// `openaiToClaudeRequestForAntigravity`.
#[napi(js_name = "openaiToClaudeRequestForAntigravity")]
pub fn openai_to_claude_request_for_antigravity(
    model: String,
    body: String,
    stream: String,
    env: String,
) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let body = js_bridge::js::from_json(&body)?;
        let stream = js_bridge::js::from_json(&stream)?;
        let env = js_bridge::js::from_json(&env)?;
        let out = port::openai_to_claude_request_for_antigravity(model, body, stream, env)?;
        js_bridge::js::to_json(&out)
    })
}
