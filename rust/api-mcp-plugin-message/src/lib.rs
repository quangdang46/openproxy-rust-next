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

/// Unknown-plugin rejection (`route.js:9`).
pub fn unknown_plugin_body(plugin: &str) -> (u16, Value) {
    port::unknown_plugin_body(plugin)
}

/// Catch body (`route.js:17`).
pub fn error_body(message: Option<&str>) -> (u16, Value) {
    port::error_body(message)
}
