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

/// `MINIMAX_VOICE_ENDPOINTS` (`route.js:4-7`).
pub fn endpoint_for(provider: &str) -> Option<&'static str> {
    port::endpoint_for(provider)
}

/// Query defaults (`route.js:68-69`).
pub fn parse_query(request: &Value) -> (String, String) {
    port::parse_query(request)
}

/// `inferLanguage(voiceId)` (`route.js:16-20`).
pub fn infer_language(voice_id: Option<&str>) -> String {
    port::infer_language(voice_id)
}

/// `addVoice` (`route.js:22-26`).
pub fn add_voice(by_lang: &mut Map<String, Value>, code: &str, voice: Value) {
    port::add_voice(by_lang, code, voice)
}

/// `normalizeMiniMaxVoices(data)` (`route.js:28-59`).
pub fn normalize_voices(data: &Value) -> Value {
    port::normalize_voices(data)
}

/// Response body (`route.js:105-109`).
pub fn shape_response(normalized: &Value, lang_filter: Option<&str>) -> Value {
    port::shape_response(normalized, lang_filter)
}
