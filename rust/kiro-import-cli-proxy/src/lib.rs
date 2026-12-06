//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `rawAuth` selection (`route.js:12`).
pub fn select_raw_auth(body: &Value) -> Value {
    port::select_raw_auth(body)
}

/// DB payload shaping (`route.js:15`).
pub fn build_connection_payload(token_data: &Value) -> Value {
    port::build_connection_payload(token_data)
}

/// POST success body (`route.js:26`).
pub fn success_body(connection: &Value) -> Value {
    port::success_body(connection)
}
