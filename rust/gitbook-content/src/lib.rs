// Real-Rust port, migrated off the rust-anything scaffold. Pure
// cores are ported for real in `port::`; IO stays JS (handlers
// returning `js_only` are called out per helper).
// `src/napi.rs` stays behind the non-default `napi-compat`
// feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `DEFAULT_LANG` (`languages.js:9`).
pub const DEFAULT_LANG: &str = port::DEFAULT_LANG;

/// Lang resolution (`content.js:15`).
pub fn resolve_lang(lang: &Value, valid_lang: bool) -> String {
    port::resolve_lang(lang, valid_lang)
}

/// Slug of one relative path (`content.js:34`).
pub fn slug_of(relative_path: &str) -> Option<Vec<String>> {
    port::slug_of(relative_path)
}

/// All-slugs shaping (`content.js:21`).
pub fn slugs_from(relative_paths: &[String]) -> Vec<Value> {
    port::slugs_from(relative_paths)
}

/// Slug-path normalisation (`content.js:16`).
pub fn slug_path(slug: &Value) -> String {
    port::slug_path(slug)
}
