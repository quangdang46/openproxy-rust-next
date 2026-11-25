//! JS bindings for `open-sse/services/capacityAdapter.js` — the pure
//! synchronous exports (`getCapacityAdapterConfig`,
//! `getCapacityAdapterModels`, `getCapacityAdapterStrategy`,
//! `getActiveAdapterStrategy`, `stripHistoryForContext`).
//! `augmentModelsWithCapacityAdapter` / `withCapacityAdapterStripping`
//! stay JS-side (need `getCapabilitiesForModel` per model).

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

json_fn2!(get_capacity_adapter_config, "getCapacityAdapterConfig");
json_fn1!(get_capacity_adapter_models, "getCapacityAdapterModels");
json_fn2!(get_capacity_adapter_strategy, "getCapacityAdapterStrategy");
json_fn2!(get_active_adapter_strategy, "getActiveAdapterStrategy");
json_fn2!(strip_history_for_context, "stripHistoryForContextPlan");
