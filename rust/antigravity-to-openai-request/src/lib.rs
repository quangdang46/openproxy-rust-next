//! JS bindings for `rust/antigravity-to-openai-request/oracle.mjs`: generated from the signatures in `port.rs` by rust-anything.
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

/// `antigravityToOpenAIRequest`.
#[napi(js_name = "antigravityToOpenAIRequest")]
pub fn antigravity_to_openai_request(
    model: String,
    body: String,
    stream: String,
) -> napi::Result<String> {
    run(move || {
        let model = crate::js::from_json(&model)?;
        let body = crate::js::from_json(&body)?;
        let stream = crate::js::from_json(&stream)?;
        let out = port::antigravity_to_openai_request(model, body, stream)?;
        crate::js::to_json(&out)
    })
}
