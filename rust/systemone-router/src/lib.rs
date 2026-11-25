//! JS bindings for `open-sse/services/systemoneRouter.js` — the pure
//! synchronous exports (`extractPromptState`, `buildChoiceCriteria`,
//! `parseSystemOneRouteAnswer`, `orderModelsByChoice`). The sticky-session
//! store fns stay JS-side.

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

json_fn2!(extract_prompt_state, "extractPromptState");
json_fn1!(build_choice_criteria, "buildChoiceCriteria");
json_fn1!(parse_system_one_route_answer, "parseSystemOneRouteAnswer");
json_fn2!(order_models_by_choice, "orderModelsByChoice");
