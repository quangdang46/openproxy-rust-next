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

/// Outer `{step, body}` pre-check (`route.js:11`).
pub fn outer_precheck(body: &Value) -> Option<Value> {
    port::outer_precheck(body)
}

/// `body.body || body` unwrap (`route.js:18`).
pub fn unwrap_body(body: &Value) -> Value {
    port::unwrap_body(body)
}

/// `stream !== false` flag (`route.js:32`).
pub fn stream_flag(body: &Value) -> bool {
    port::stream_flag(body)
}

/// Step-3 `{provider, model}` pre-check (`route.js:47`).
pub fn step3_precheck(body: &Value) -> Option<Value> {
    port::step3_precheck(body)
}

/// First connection with `isActive !== false` (`route.js:61`).
pub fn first_active_connection(connections: &[Value]) -> Option<Value> {
    port::first_active_connection(connections)
}

/// Step-3 credentials projection (`route.js:66`).
pub fn project_credentials(connection: &Value) -> Value {
    port::project_credentials(connection)
}
