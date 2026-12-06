//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::{Map, Value};

/// `addToLang(code, voice)` grouping step (`route.js:28`).
pub fn add_to_lang(by_lang: &mut Map<String, Value>, code: &str, voice: &Value, lang_name: &str) {
    port::add_to_lang(by_lang, code, voice, lang_name)
}

/// Primary + verified language grouping (`route.js:48`).
pub fn group_voices<F: Fn(&str) -> String>(voices: &[Value], lang_name_of: F) -> Map<String, Value> {
    port::group_voices(voices, lang_name_of)
}
