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

/// `AUTH_EXPIRED_PATTERNS` (`route.js:9`).
pub const AUTH_EXPIRED_PATTERNS: &[&str] = port::AUTH_EXPIRED_PATTERNS;

/// Auth-expired result scan (`route.js:11`).
pub fn is_auth_expired_result(result: &Value) -> bool {
    port::is_auth_expired_result(result)
}

/// Auth-expired error scan (`route.js:18`).
pub fn is_auth_expired_error(message: Option<&str>) -> bool {
    port::is_auth_expired_error(message)
}

/// Connection guard (`route.js:50`).
pub fn connection_guard(connection: &Value) -> Result<(bool, bool), (u16, Value)> {
    port::connection_guard(connection)
}

/// Proxy-options shaping (`route.js:67`).
pub fn proxy_options(proxy_config: &Value) -> Value {
    port::proxy_options(proxy_config)
}

/// Consume-result -> response (`route.js:22`).
pub fn consume_response(result: &Value, redeem_request_id: &str) -> (u16, Value) {
    port::consume_response(result, redeem_request_id)
}
