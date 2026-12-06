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

/// `isThinkingModel` (`stream-format.js:6`).
pub fn is_thinking_model(model: Value) -> Result<Value, String> { port::is_thinking_model(model) }
/// `isSearchModel` (`stream-format.js:10`).
pub fn is_search_model(model: Value) -> Result<Value, String> { port::is_search_model(model) }
/// `cleanDeepSeekToken`.
pub fn clean_deep_seek_token(text: Value) -> Result<Value, String> { port::clean_deep_seek_token(text) }
/// `formatStreamContent`.
pub fn format_stream_content(raw: Value, model: Value) -> Result<Value, String> { port::format_stream_content(raw, model) }
/// `appendSearchCitations`.
pub fn append_search_citations(search_results: Value, model: Value) -> Result<Value, String> { port::append_search_citations(search_results, model) }
