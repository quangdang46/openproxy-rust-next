//! The Rust port of `open-sse/executors/deepseek-web/`.
//!
//! Nothing here needs porting:
//! - `stream-format.js` is a pure re-export of the `deepseek-stream-format`
//!   native crate — already RUST_PASS (diff 1387/1387); the JS wrapper adds
//!   no logic, so `enable` keeps it calling the same `.node`.
//! - `requestDeepSeekPowChallenge` (pow.js) does `fetch()` to
//!   chat.deepseek.com — network I/O stays JS-side.
//!
//! See `js_only` in rust-anything.json. Stubs keep the binding shape.

#![forbid(unsafe_code)]

/// js_only: re-export of `deepseek-stream-format` native `isThinkingModel`.
pub fn is_thinking_model(model: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &model;
    Err("js_only: export stays JS-side (see rust-anything.json)".into())
}

/// js_only: re-export of `deepseek-stream-format` native `isSearchModel`.
pub fn is_search_model(model: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &model;
    Err("js_only: export stays JS-side (see rust-anything.json)".into())
}

/// js_only: re-export of `deepseek-stream-format` native `cleanDeepSeekToken`.
pub fn clean_deep_seek_token(text: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &text;
    Err("js_only: export stays JS-side (see rust-anything.json)".into())
}

/// js_only: re-export of `deepseek-stream-format` native `formatStreamContent`.
pub fn format_stream_content(
    raw: serde_json::Value,
    model: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&raw, &model);
    Err("js_only: export stays JS-side (see rust-anything.json)".into())
}

/// js_only: re-export of `deepseek-stream-format` native `appendSearchCitations`.
pub fn append_search_citations(
    search_results: serde_json::Value,
    model: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&search_results, &model);
    Err("js_only: export stays JS-side (see rust-anything.json)".into())
}

/// js_only: `fetch()` to chat.deepseek.com `create_pow_challenge`.
pub async fn request_deep_seek_pow_challenge(
    options: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = &options;
    Err("js_only: export stays JS-side (see rust-anything.json)".into())
}
