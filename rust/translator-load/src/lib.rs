//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

/// GET file pre-checks (`route.js:8-22`); `None` = may read.
pub fn load_precheck(file: Option<&str>) -> Option<serde_json::Value> {
    port::load_precheck(file)
}
