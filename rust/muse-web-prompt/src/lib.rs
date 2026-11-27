//! JS bindings for `open-sse/executors/muse-web/prompt.js`: the ported
//! exports take one JSON-encoded `messages` argument each.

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

/// `messageTurns(messages)` — role/text pairs.
#[napi(js_name = "messageTurns")]
pub fn message_turns(messages: String) -> napi::Result<String> {
    run(move || {
        let messages = crate::js::from_json(&messages)?;
        let out = port::message_turns(&messages)?;
        crate::js::to_json(&out)
    })
}

/// `flattenMessages(messages)` — single prompt + extracted images.
#[napi(js_name = "flattenMessages")]
pub fn flatten_messages(messages: String) -> napi::Result<String> {
    run(move || {
        let messages = crate::js::from_json(&messages)?;
        let out = port::flatten_messages(&messages)?;
        crate::js::to_json(&out)
    })
}
