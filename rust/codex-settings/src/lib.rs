//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound GET/POST/DELETE handlers stay JS (`js_only` stubs).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `has9RouterConfig(configText)`.
pub fn has_9_router_config(config: &str) -> bool {
    port::has_9_router_config(config)
}

/// `parsedToWritable(obj)` — `obj ?? {}`.
pub fn parsed_to_writable(obj: Option<Value>) -> Value {
    port::parsed_to_writable(obj)
}

/// `setNestedSection(obj, dottedKey, value)`.
pub fn set_nested_section(obj: &mut Value, dotted_key: &str, value: Value) {
    port::set_nested_section(obj, dotted_key, value)
}

/// `deleteNestedSection(obj, dottedKey)`.
pub fn delete_nested_section(obj: &mut Value, dotted_key: &str) {
    port::delete_nested_section(obj, dotted_key)
}
