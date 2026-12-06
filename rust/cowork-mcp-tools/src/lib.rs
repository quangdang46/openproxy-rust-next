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

/// `TIMEOUT_MS` (`route.js:7`).
pub const TIMEOUT_MS: i64 = port::TIMEOUT_MS;
/// Protocol version (`route.js:15`).
pub const PROTOCOL_VERSION: &str = port::PROTOCOL_VERSION;
/// Base headers (`route.js:12`).
pub fn base_headers() -> Value { port::base_headers() }
/// initialize payload (`route.js:24`).
pub fn initialize_payload() -> Value { port::initialize_payload() }
/// initialized payload (`route.js:46`).
pub fn initialized_payload() -> Value { port::initialized_payload() }
/// tools/list payload (`route.js:54`).
pub fn tools_list_payload() -> Value { port::tools_list_payload() }
/// Auth status (`route.js:30`).
pub fn is_auth_status(status: i64) -> bool { port::is_auth_status(status) }
/// Auth body (`route.js:31`).
pub fn auth_body() -> Value { port::auth_body() }
/// Init error (`route.js:33`).
pub fn init_error_body(status: i64) -> Value { port::init_error_body(status) }
/// SSE result extraction (`route.js:62`).
pub fn extract_sse_result(text: &str) -> Option<Value> { port::extract_sse_result(text) }
/// Tools mapping (`route.js:75`).
pub fn map_tools(parsed: &Value) -> Value { port::map_tools(parsed) }
/// Catch body (`route.js:80`).
pub fn error_body(name: Option<&str>, message: Option<&str>) -> Value { port::error_body(name, message) }
