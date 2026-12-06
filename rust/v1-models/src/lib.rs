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

/// `parseOpenAIStyleModels(data)` (`route.js:172`).
pub fn parse_openai_style_models(data: &Value) -> Value {
    port::parse_openai_style_models(data)
}

/// `modelKind(model)` (`route.js:195`).
pub fn model_kind(model: &Value) -> &'static str {
    port::model_kind(model)
}

/// `inferKindFromUnknownModelId(modelId)` (`route.js:203`).
pub fn infer_kind_from_unknown_model_id(model_id: &str) -> &'static str {
    port::infer_kind_from_unknown_model_id(model_id)
}

/// `providerMatchesKinds(provider, kindFilter)` (`route.js:270`).
pub fn provider_matches_kinds(provider: Option<&Value>, kind_filter: &[&str]) -> bool {
    port::provider_matches_kinds(provider, kind_filter)
}

/// `comboMatchesKinds(combo, kindFilter)` (`route.js:280`).
pub fn combo_matches_kinds(combo: &Value, kind_filter: &[&str]) -> bool {
    port::combo_matches_kinds(combo, kind_filter)
}
