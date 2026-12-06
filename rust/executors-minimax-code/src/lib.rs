// Real-Rust port, migrated off the rust-anything scaffold. Pure
// cores are ported for real in `port::`; IO stays JS (handlers
// returning `js_only` are called out per helper).
// `src/napi.rs` stays behind the non-default `napi-compat`
// feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// Quota-marker check (`minimax-code.js:12`).
pub fn quota_re_matches(text: &str) -> bool { port::quota_re_matches(text) }
/// `classifyQuotaResponse` (`minimax-code.js:17`).
pub fn classify_quota_response(status: Value, text: Value) -> Result<Value, String> { port::classify_quota_response(status, text) }
