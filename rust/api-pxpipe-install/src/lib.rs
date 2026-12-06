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

/// `PXPIPE_PACKAGE` (`install.js:7`).
pub const PXPIPE_PACKAGE: &str = port::PXPIPE_PACKAGE;
/// Install timeout ms (`install.js:9`).
pub const INSTALL_TIMEOUT_MS: i64 = port::INSTALL_TIMEOUT_MS;
/// Route `maxDuration` seconds (`route.js:7`).
pub const MAX_DURATION_SECS: i64 = port::MAX_DURATION_SECS;

/// Success merge (`route.js:13`).
pub fn install_body(info: &Value, health: &Value) -> Value {
    port::install_body(info, health)
}

/// Catch body (`route.js:15`).
pub fn error_body(message: &str, code: Option<&str>) -> (u16, Value) {
    port::error_body(message, code)
}
