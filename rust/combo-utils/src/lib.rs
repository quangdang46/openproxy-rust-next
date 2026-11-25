//! JS bindings for the pure synchronous helpers in
//! `open-sse/services/combo.js` — `detectRequiredCapabilities`,
//! `isZeroContentResponse`, `getComboModelsFromData`.
//! State/stream/async exports stay JS-side (see port.rs header).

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

macro_rules! json_fn1 {
    ($rust:ident, $js:literal) => {
        #[napi(js_name = $js)]
        pub fn $rust(arg0: String) -> napi::Result<String> {
            run(move || {
                let v = crate::js::from_json(&arg0)?;
                let out = port::$rust(v)?;
                crate::js::to_json(&out)
            })
        }
    };
}

macro_rules! json_fn2 {
    ($rust:ident, $js:literal) => {
        #[napi(js_name = $js)]
        pub fn $rust(arg0: String, arg1: String) -> napi::Result<String> {
            run(move || {
                let a = crate::js::from_json(&arg0)?;
                let b = crate::js::from_json(&arg1)?;
                let out = port::$rust(a, b)?;
                crate::js::to_json(&out)
            })
        }
    };
}

json_fn1!(detect_required_capabilities, "detectRequiredCapabilities");
json_fn1!(is_zero_content_response, "isZeroContentResponse");
json_fn2!(get_combo_models_from_data, "getComboModelsFromData");
