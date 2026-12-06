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

/// `parseOpenAIStyleModels(data)` (`route.js:25`).
pub fn parse_openai_style_models(data: &Value) -> Value {
    port::parse_openai_style_models(data)
}

/// `data.data || []` / `data.models || []` (`route.js:189`).
pub fn pick_list_field(data: &Value, field: &str) -> Value {
    port::pick_list_field(data, field)
}

/// `parseGeminiCliModels(data)` (`route.js:30`).
pub fn parse_gemini_cli_models(data: &Value) -> Vec<Value> {
    port::parse_gemini_cli_models(data)
}

/// `appendCodexReviewModels(models)` (`route.js:53`).
pub fn append_codex_review_models(models: &Value) -> Vec<Value> {
    port::append_codex_review_models(models)
}

/// `parseCodexModels(data)` (`route.js:72`).
pub fn parse_codex_models(data: &Value) -> Vec<Value> {
    port::parse_codex_models(data)
}

/// claude `parseResponse` (`route.js:203`).
pub fn parse_claude_models(data: &Value) -> Vec<Value> {
    port::parse_claude_models(data)
}

/// github `parseResponse` (`route.js:249`).
pub fn parse_github_models(data: &Value) -> Vec<Value> {
    port::parse_github_models(data)
}

/// `createOpenAIModelsConfig(url)` (`route.js:74`).
pub fn create_openai_models_config(url: &str) -> Value {
    port::create_openai_models_config(url)
}

/// `getStaticProviderModels` mapping (`route.js:92`).
pub fn normalize_static_models(models: &[Value]) -> Vec<Value> {
    port::normalize_static_models(models)
}

/// `normalizeRoutedNousModels` shaping (`route.js:83`).
pub fn route_nous_models(models: &[Value]) -> Vec<Value> {
    port::route_nous_models(models)
}
