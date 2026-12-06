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

/// `data.tts || []` (`route.js:28`).
pub fn tts_models(data: &Value) -> Vec<Value> {
    port::tts_models(data)
}

/// Languages of one model (`route.js:33-35`).
pub fn model_languages(m: &Value) -> Vec<String> {
    port::model_languages(m)
}

/// Gender tag (`route.js:49`).
pub fn gender_of(m: &Value) -> String {
    port::gender_of(m)
}

/// Groups TTS models by language (`route.js:30-54`); `lang_names` is
/// the JS `Intl.DisplayNames` result passed in.
pub fn group_voices(models: &[Value], lang_names: &Map<String, Value>) -> (Vec<Value>, Map<String, Value>) {
    port::group_voices(models, lang_names)
}

/// Response body (`route.js:58-61`).
pub fn shape_response(languages: Vec<Value>, by_lang: Map<String, Value>, lang_filter: Option<&str>) -> Value {
    port::shape_response(languages, by_lang, lang_filter)
}
