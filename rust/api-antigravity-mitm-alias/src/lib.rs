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

/// GET envelope (`route.js:14`).
pub fn aliases_body(aliases: &Value) -> Value { port::aliases_body(aliases) }
/// GET catch body (`route.js:17`).
pub fn fetch_error_body() -> (u16, Value) { port::fetch_error_body() }
/// PUT validation (`route.js:26`).
pub fn validate_put_input(body: &Value) -> Result<(String, Value), (u16, Value)> { port::validate_put_input(body) }
/// DNS gate (`route.js:31`).
pub fn dns_gate(tool: &str, dns_status: &Value) -> Result<(), (u16, Value)> { port::dns_gate(tool, dns_status) }
/// Mapping filter (`route.js:39`).
pub fn filter_mappings(mappings: &Value) -> Value { port::filter_mappings(mappings) }
/// PUT catch body (`route.js:51`).
pub fn save_error_body() -> (u16, Value) { port::save_error_body() }
