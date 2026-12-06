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

/// `DNS_WARMUP_DELAY_MS` (`route.js:6`).
pub const DNS_WARMUP_DELAY_MS: i64 = port::DNS_WARMUP_DELAY_MS;
/// Catch body.
pub fn error_body(message: &str) -> (u16, Value) { port::error_body(message) }
