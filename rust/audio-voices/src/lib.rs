//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS routes are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `PROVIDER_API` keys (`route.js:5-11`).
pub fn provider_api_keys() -> [&'static str; 5] {
    port::provider_api_keys()
}

/// Provider guard (`route.js:27`).
pub fn is_valid_provider(provider: &str) -> bool {
    port::is_valid_provider(provider)
}

/// `PROVIDER_API[provider](origin)` (`route.js:5-11`).
pub fn provider_url(provider: &str, origin: &str) -> Option<String> {
    port::provider_url(provider, origin)
}

/// Appends `lang` (`route.js:41`).
pub fn url_with_lang(base_url: &str, lang: Option<&str>) -> String {
    port::url_with_lang(base_url, lang)
}

/// `encodeURIComponent` (`route.js:41`).
pub fn encode_uri_component(value: &str) -> String {
    port::encode_uri_component(value)
}

/// Provider-guard error body (`route.js:29`).
pub fn provider_error_body() -> Value {
    port::provider_error_body()
}

/// Voice list extraction (`route.js:53-55`).
pub fn raw_voices(data: &Value, lang: bool) -> Vec<Value> {
    port::raw_voices(data, lang)
}

/// Voice-row mapping (`route.js:59-65`).
pub fn shape_voice(v: &Value, alias: &str) -> Value {
    port::shape_voice(v, alias)
}

/// `{ object: "list", data }` payload (`route.js:67`).
pub fn list_body(rows: Vec<Value>) -> Value {
    port::list_body(rows)
}
