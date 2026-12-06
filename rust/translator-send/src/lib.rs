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

/// `persistRefreshedCredentials` update shaping (`route.js:7`).
pub fn refreshed_update_data(connection: &Value, new_credentials: &Value, now_ms: i64) -> Value {
    port::refreshed_update_data(connection, new_credentials, now_ms)
}

/// POST `{provider, model, body}` pre-check (`route.js:38`).
pub fn send_precheck(body: &Value) -> Option<Value> {
    port::send_precheck(body)
}

/// First connection with `isActive !== false` (`route.js:44`).
pub fn first_active_connection(connections: &[Value]) -> Option<Value> {
    port::first_active_connection(connections)
}

/// POST credentials projection (`route.js:49`).
pub fn project_credentials(connection: &Value) -> Value {
    port::project_credentials(connection)
}
