//! NAPI bindings for `js/9router/open-sse/executors/chatgpt-web/imageSniff.js`,
//! preserved verbatim from the rust-anything scaffold for the `napi-compat`
//! transition feature. Regenerate-era code — do not extend; this module is
//! scheduled for deletion with the feature (see `Cargo.toml`).

// `#[napi]` fns are only reachable through napi-rs' generated registrar;
// rustc's dead-code pass flags them (and their helpers) in non-cdylib
// test builds. The whole module is transitional verbatim scaffold.
#![allow(dead_code)]

use napi_derive::napi;
use serde_json::Value;

use crate::port;
use js_bridge::js;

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
    js::from_json(s)
}

macro_rules! json_fn1 {
    ($rust:ident, $js:literal) => {
        #[napi(js_name = $js)]
        pub fn $rust(a0: String) -> napi::Result<String> {
            run(move || {
                let out = port::$rust(&parse_arg(&a0)?)?;
                js::to_json(&out)
            })
        }
    };
}

json_fn1!(sniff_image_format, "sniffImageFormat");
json_fn1!(sniff_image_dimensions, "sniffImageDimensions");
