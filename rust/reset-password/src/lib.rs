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

/// `{ password: null }` update payload (`route.js:8`).
pub fn reset_password_update() -> Value {
    port::reset_password_update()
}

/// Success response (`route.js:9`).
pub fn reset_password_success() -> Value {
    port::reset_password_success()
}
