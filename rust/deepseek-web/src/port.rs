//! Pure cores ported from
//! `open-sse/executors/deepseek-web/stream-format.js` — the live
//! JS delegates every export to the native crate already ported
//! in `rust/deepseek-stream-format`
//! (`is_thinking_model`/`is_search_model`/
//! `clean_deep_seek_token`/`format_stream_content`/
//! `append_search_citations`); the PoW challenge request stays
//! JS. This crate's typed surface mirrors that port (JS
//! semantics: `model.toLowerCase()` receiver throws on
//! non-strings, reproduced via `Err`).

#![forbid(unsafe_code)]

use serde_json::{json, Value};

fn as_str(v: &Value, what: &str) -> Result<String, String> {
    match v {
        Value::String(s) => Ok(s.clone()),
        _ => Err(format!("TypeError: {what}.toLowerCase is not a function")),
    }
}

/// `isThinkingModel` (`stream-format.js:6`): lowercase includes
/// `think`/`r1`/`reason`.
pub fn is_thinking_model(model: Value) -> Result<Value, String> {
    let m = as_str(&model, "model")?.to_lowercase();
    Ok(Value::Bool(m.contains("think") || m.contains("r1") || m.contains("reason")))
}

/// `isSearchModel` (`stream-format.js:10`): lowercase includes
/// `search`/`fold`.
pub fn is_search_model(model: Value) -> Result<Value, String> {
    let m = as_str(&model, "model")?.to_lowercase();
    Ok(Value::Bool(m.contains("search") || m.contains("fold")))
}

/// `cleanDeepSeekToken`.
pub fn clean_deep_seek_token(text: Value) -> Result<Value, String> {
    let t = as_str(&text, "text")?;
    Ok(json!(deepseek_stream_format_rs::clean_deep_seek_token(&t)))
}

/// `formatStreamContent`.
pub fn format_stream_content(raw: Value, model: Value) -> Result<Value, String> {
    let raw_s = as_str(&raw, "text")?;
    let model_s = as_str(&model, "model")?;
    Ok(json!(deepseek_stream_format_rs::format_stream_content(&raw_s, &model_s)))
}

/// `appendSearchCitations`.
pub fn append_search_citations(search_results: Value, model: Value) -> Result<Value, String> {
    let model_s = as_str(&model, "model")?;
    let arr = search_results.as_array().cloned().unwrap_or_default();
    Ok(json!(deepseek_stream_format_rs::append_search_citations(&arr, &model_s)?))
}

/// PoW challenge — network IO; stays JS.
pub async fn request_deep_seek_pow_challenge(arg: Value) -> Result<Value, String> {
    let _ = &arg;
    Err("js_only: requestDeepSeekPowChallenge stays in JS (network IO)".to_string())
}
