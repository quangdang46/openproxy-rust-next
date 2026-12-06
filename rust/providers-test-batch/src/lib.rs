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

/// `isCompatibleProvider(providerId)` (`route.js:35`).
pub fn is_compatible_provider(provider_id: &Value) -> bool {
    port::is_compatible_provider(provider_id)
}

/// `getAuthGroup(providerId, connection)` (`route.js:12`).
pub fn get_auth_group(provider_id: &Value, connection: Option<&Value>, free: &[&str], oauth: &[&str], apikey: &[&str]) -> String {
    port::get_auth_group(provider_id, connection, free, oauth, apikey)
}
