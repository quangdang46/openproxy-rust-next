//! NAPI bindings for `open-sse/providers/thinkingLevels.js`, preserved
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

/// `getThinkingLevels(provider, model, caps)` — caps injected by index.cjs.
#[napi(js_name = "getThinkingLevels")]
pub fn get_thinking_levels(provider: String, model: String, caps: String) -> napi::Result<String> {
    run(move || {
        let provider = js_bridge::js::from_json(&provider)?;
        let model = js_bridge::js::from_json(&model)?;
        let caps = js_bridge::js::from_json(&caps)?;
        let out = port::get_thinking_levels(provider, model, caps)?;
        js_bridge::js::to_json(&out)
    })
}

/// `kiroEffortPath(model)` — the kiro effort-path predicate
/// (`resolveKiroEffortPath` port). index.cjs runs it before resolving caps
/// so the kiro early return inside getThinkingLevels keeps its exact order.
#[napi(js_name = "kiroEffortPath")]
pub fn kiro_effort_path(model: String) -> napi::Result<String> {
    run(move || {
        let model = js_bridge::js::from_json(&model)?;
        js_bridge::js::to_json(&port::kiro_effort_path(&model))
    })
}
