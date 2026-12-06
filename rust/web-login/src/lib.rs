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

/// `webLoginRows` filter/sort (`route.js:57`).
pub fn web_login_rows(connections: &[Value]) -> Vec<Value> {
    port::web_login_rows(connections)
}

/// The `existing` match (`route.js:61`).
pub fn existing_web_login_row(rows: &[Value], email: &str) -> Option<Value> {
    port::existing_web_login_row(rows, email)
}

/// Duplicate rows to delete (`route.js:77`).
pub fn duplicate_web_login_rows(rows: &[Value], kept_id: &Value, email: &str) -> Vec<Value> {
    port::duplicate_web_login_rows(rows, kept_id, email)
}
