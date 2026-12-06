//! NAPI bindings for `open-sse/services/kimchiModels.js`, preserved
//! verbatim from the rust-anything scaffold for the `napi-compat`
//! transition feature. Regenerate-era code — do not extend; this module
//! is scheduled for deletion with the feature (see `Cargo.toml`).

use napi_derive::napi;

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

macro_rules! json_fn {
    ($rust:ident, $js:literal) => {
        #[napi(js_name = $js)]
        pub fn $rust(arg0: String) -> napi::Result<String> {
            run(move || {
                let v = js_bridge::js::from_json(&arg0)?;
                let out = port::$rust(v)?;
                js_bridge::js::to_json(&out)
            })
        }
    };
}

json_fn!(build_kimchi_models_url, "buildKimchiModelsUrl");
json_fn!(normalize_kimchi_model, "normalizeKimchiModel");
