//! JS bindings for `open-sse/executors/gemini-web/capabilities.js` — the pure
//! request-contract guards. `GEMINI_WEB_UNSUPPORTED_CONTROL_CODE` stays JS.

use napi_derive::napi;
use serde_json::Value;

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

fn parse_arg(s: &str) -> Result<Value, String> {
    crate::js::from_json(s)
}

macro_rules! json_fn1 {
    ($rust:ident, $js:literal) => {
        #[napi(js_name = $js)]
        pub fn $rust(a0: String) -> napi::Result<String> {
            run(move || {
                let out = port::$rust(&parse_arg(&a0)?);
                crate::js::to_json(&out)
            })
        }
    };
}

json_fn1!(is_forcing_tool_choice, "isForcingToolChoice");
json_fn1!(requests_thinking_budget, "requestsThinkingBudget");
json_fn1!(
    check_gemini_web_unsupported_controls,
    "checkGeminiWebUnsupportedControls"
);
