//! NAPI bindings for `js/9router/open-sse/translator/request/antigravity-to-openai.js`,
//! preserved verbatim from the rust-anything scaffold for the `napi-compat`
//! transition feature. Regenerate-era code — do not extend; this module is
//! scheduled for deletion with the feature (see `Cargo.toml`).

use napi_derive::napi;

use crate::port;

#[allow(unused_imports)]
use serde_json::Value;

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

/// `antigravityToOpenAIRequest`.
#[napi(js_name = "antigravityToOpenAIRequest")]
pub fn antigravity_to_openai_request(
    model: String,
    body: String,
    stream: String,
) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        let body = js_bridge::js::from_json(&body)?;
        let stream = js_bridge::js::from_json(&stream)?;
        let out = port::antigravity_to_openai_request(model, body, stream)?;
        js_bridge::js::to_json(&out)
    })
}
