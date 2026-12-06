//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `maskName(name)` (`route.js:27`).
pub fn mask_name(name: &Value) -> Value {
    port::mask_name(name)
}

/// `sanitize(c)` (`route.js:33`).
pub fn sanitize(c: &Value) -> Value {
    port::sanitize(c)
}

/// `parsePositiveInt(value, fallback)` (`route.js:53`).
pub fn parse_positive_int(value: Option<&Value>, fallback: i64) -> i64 {
    port::parse_positive_int(value, fallback)
}

/// `sortConnections(connections, sort)` (`route.js:58`).
pub fn sort_connections(connections: &[Value], sort: &str, supported: &[&str]) -> Vec<Value> {
    port::sort_connections(connections, sort, supported)
}

/// `isUsageEligible(connection)` (`route.js:47`) over explicit tables.
pub fn is_usage_eligible(connection: &Value, supported: &[&str], apikey_providers: &[&str]) -> bool {
    port::is_usage_eligible(connection, supported, apikey_providers)
}
