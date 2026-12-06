//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

/// `resolveCliApiKey` caller-key branch (`resolveApiKey.js:25`);
/// `None` means the JS side falls back to the DB.
pub fn caller_key(caller_key: Option<&str>) -> Option<String> {
    port::caller_key(caller_key)
}
