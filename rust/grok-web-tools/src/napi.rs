//! JS bindings for `open-sse/executors/grok-web-tools.js` — all seven
//! exports, preserved verbatim from the rust-anything scaffold for the
//! `napi-compat` transition feature — do not extend; scheduled for
//! deletion with the feature (see `Cargo.toml`).

#![allow(dead_code)]

use napi_derive::napi;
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

fn parse_arg(s: &str) -> Result<Value, String> {
    js_bridge::js::from_json(s)
}

fn out_value(v: Value) -> Result<String, String> {
    js_bridge::js::to_json(&v)
}

fn out_units(units: Vec<u16>) -> Result<String, String> {
    js_bridge::js::to_json(&js_bridge::js::utf16_string(&units))
}

#[napi(js_name = "buildToolRegistry")]
pub fn build_tool_registry(a0: String) -> napi::Result<String> {
    run(move || {
        let out = port::build_tool_registry(&parse_arg(&a0)?)?;
        out_value(out)
    })
}

#[napi(js_name = "buildClientToolManifest")]
pub fn build_client_tool_manifest(a0: String, a1: String) -> napi::Result<String> {
    run(move || {
        let units = port::build_client_tool_manifest(&parse_arg(&a0)?, &parse_arg(&a1)?)?;
        out_units(units)
    })
}

#[napi(js_name = "buildGrokMessage")]
pub fn build_grok_message(a0: String, a1: String, a2: String) -> napi::Result<String> {
    run(move || {
        let units = port::build_grok_message(&parse_arg(&a0)?, &parse_arg(&a1)?, &parse_arg(&a2)?)?;
        out_units(units)
    })
}

#[napi(js_name = "mapNativeToolCard")]
pub fn map_native_tool_card(a0: String, a1: String, a2: String) -> napi::Result<String> {
    run(move || {
        let out = port::map_native_tool_card(&parse_arg(&a0)?, &parse_arg(&a1)?, &parse_arg(&a2)?)?;
        out_value(out)
    })
}

#[napi(js_name = "parseClientToolCallMarkup")]
pub fn parse_client_tool_call_markup(a0: String, a1: String) -> napi::Result<String> {
    run(move || {
        let out = port::parse_client_tool_call_markup(&parse_arg(&a0)?, &parse_arg(&a1)?)?;
        out_value(out)
    })
}

#[napi(js_name = "hasOpenToolCallMarkup")]
pub fn has_open_tool_call_markup(a0: String) -> napi::Result<String> {
    run(move || {
        let out = port::has_open_tool_call_markup(&parse_arg(&a0)?)?;
        out_value(Value::Bool(out))
    })
}

#[napi(js_name = "stripClientToolManifest")]
pub fn strip_client_tool_manifest(a0: String) -> napi::Result<String> {
    run(move || {
        let units = port::strip_client_tool_manifest(&parse_arg(&a0)?)?;
        out_units(units)
    })
}
