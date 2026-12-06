//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS routes are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::{Map, Value};

/// `fullModel` for built-in rows (`route.js:21`).
pub fn full_model(provider: &str, model: &str) -> String {
    port::full_model(provider, model)
}

/// `routedModel` (`route.js:23`).
pub fn routed_model(provider_alias: &str, model: &str) -> String {
    port::routed_model(provider_alias, model)
}

/// The custom-models filter (`route.js:51-55`).
pub fn filter_custom(custom: &[Value], seen_full: &[String], seen_routed: &[String]) -> Vec<Value> {
    port::filter_custom(custom, seen_full, seen_routed)
}

/// Shapes one surviving custom row (`route.js:56-76`).
pub fn shape_custom(m: &Value, alias_to_id: &Map<String, Value>, caps: &Value, aliases: &Map<String, Value>) -> (String, Value) {
    port::shape_custom(m, alias_to_id, caps, aliases)
}

/// `seenFull`/`seenRouted` builders (`route.js:49-50`).
pub fn seen_sets(models: &[Value]) -> (Vec<String>, Vec<String>) {
    port::seen_sets(models)
}

/// PUT body validation core (`route.js:91-93`).
pub fn put_validation_error(body: &Value) -> Option<Value> {
    port::put_validation_error(body)
}

/// PUT duplicate-alias check (`route.js:98-104`).
pub fn alias_conflict(model_aliases: &Map<String, Value>, model: &str, alias: &str) -> bool {
    port::alias_conflict(model_aliases, model, alias)
}
