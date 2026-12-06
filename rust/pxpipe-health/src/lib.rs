// Real-Rust port, migrated off the rust-anything scaffold. Pure
// cores are ported for real in `port::`; IO stays JS (handlers
// returning `js_only` are called out per helper).
// `src/napi.rs` stays behind the non-default `napi-compat`
// feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// Failed-check result (`service.js:26`).
pub fn fail_body(checks: &[Value], error: &str) -> Value {
    port::fail_body(checks, error)
}

/// Successful health result (`service.js:48`).
pub fn healthy_body(checks: &[Value]) -> Value {
    port::healthy_body(checks)
}

/// One checklist entry (`service.js:29`).
pub fn check(id: &str, label: &str, ok: bool, detail: Option<&str>) -> Value {
    port::check(id, label, ok, detail)
}

/// Route catch body (`route.js:11`).
pub fn error_body(error: &str) -> (u16, Value) {
    port::error_body(error)
}
