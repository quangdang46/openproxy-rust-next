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

/// `VERCEL_API` (`route.js:4`).
pub const VERCEL_API: &str = port::VERCEL_API;
/// Fallback project name (`route.js:57`).
pub fn fallback_project_name(now_ms: i64) -> String { port::fallback_project_name(now_ms) }
/// Input validation (`route.js:56`).
pub fn validate_input(body: &Value, now_ms: i64) -> Result<(String, String), (u16, Value)> { port::validate_input(body, now_ms) }
/// Deploy payload (`route.js:70`).
pub fn deploy_payload(project_name: &str) -> Value { port::deploy_payload(project_name) }
/// Upstream error (`route.js:95`).
pub fn upstream_error_body(err_body: &Value) -> Value { port::upstream_error_body(err_body) }
/// Poll verdict type (`route.js:46`).
pub use port::PollVerdict;

/// Poll verdict (`route.js:46`).
pub fn poll_verdict(ready_state: Option<&str>) -> port::PollVerdict { port::poll_verdict(ready_state) }
/// Poll failure message (`route.js:48`).
pub fn poll_failed_message(ready_state: &str) -> String { port::poll_failed_message(ready_state) }
/// Deploy URL (`route.js:116`).
pub fn deploy_url(ready_url: &str) -> String { port::deploy_url(ready_url) }
/// Catch body (`route.js:135`).
pub fn error_body(message: Option<&str>) -> (u16, Value) { port::error_body(message) }
/// Relay source (`route.js:8-35`).
pub fn relay_function_code() -> &'static str { port::relay_function_code() }
