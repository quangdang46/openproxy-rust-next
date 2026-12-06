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

/// Connection guard (`route.js:16`).
pub fn connection_guard(connection: &Value) -> Result<String, (u16, Value)> {
    port::connection_guard(connection)
}

/// Proxy-options shaping (`route.js:22`).
pub fn proxy_options(proxy_config: &Value) -> Value {
    port::proxy_options(proxy_config)
}

/// Consume-result -> response (`route.js:33`).
pub fn consume_response(result: &Value) -> (u16, Value) {
    port::consume_response(result)
}
