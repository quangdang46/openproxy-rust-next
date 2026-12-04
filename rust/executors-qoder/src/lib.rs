//! Qoder executor helpers — real-Rust port of 9router `open-sse/executors/qoder.js`.
//!
//! Migrated off the rust-anything JS-semantics scaffold onto the typed
//! v0.2.0 API pattern: `src/{js,utf16,port}.rs` are pure Rust
//! (`serde_json` domain) and graduated to the implementation — the
//! typed functions below delegate to `port::` directly.
//! `src/wire.rs` + `src/napi.rs` are the rust-anything N-API /
//! binary-wire transition glue, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. They are slated for deletion — see the feature
//! comment in `Cargo.toml`.
//!
//! Boundary convention: request/response payloads are
//! `&serde_json::Value` because the JS originals accept arbitrary
//! parsed JSON and apply full JS coercion (`?.`, truthiness,
//! `String()`, `Number()`). Wire-marker objects
//! (`{"$undefined":…}`, `{"$num":…}`, `{"$utf16":…}`,
//! `{"$bytes":…}`, …) are honored by the port exactly like plain
//! JSON — recorded marker cases replay through the same boundary.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus through the typed API;
//! `tests/unit.rs` covers the domain rules.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust and ARE the implementation.
//! `src/wire.rs` + `src/napi.rs` are the rust-anything N-API /
//! binary-wire transition glue behind `napi-compat`.

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;


/// Extract a JS string result. The port returns `Value::String` for
/// every recorded case; a wire marker (e.g. `$utf16` lone surrogates,
/// unrepresentable in `String`) or any other shape is surfaced as an
/// error rather than silently corrupted.
fn string_result(out: Value, f: &str) -> Result<String, String> {
    match out {
        Value::String(s) => Ok(s),
        other => Err(format!("{f}: unrepresentable result {other}")),
    }
}

/// Extract a JS boolean result (predicate-style ports always produce
/// `Value::Bool`).
fn bool_result(out: Value, f: &str) -> Result<bool, String> {
    match out {
        Value::Bool(b) => Ok(b),
        other => Err(format!("{f}: unrepresentable result {other}")),
    }
}


/// `normalizeMessages(messages)` → `{messages, systemText}`.
///
/// Port of `normalizeMessages` (`open-sse/executors/qoder.js`).
pub fn normalize_messages(messages: &Value) -> Result<Value, String> {
    port::normalize_messages(messages.clone())
}

/// `normalizeContent(content)` → normalized content string.
///
/// Port of `normalizeContent` (`open-sse/executors/qoder.js`).
pub fn normalize_content(content: &Value) -> Result<String, String> {
    string_result(port::normalize_content(content.clone())?, "normalize_content")
}

/// `extractText(content)` → extracted text string.
///
/// Port of `extractText` (`open-sse/executors/qoder.js`).
pub fn extract_text(content: &Value) -> Result<String, String> {
    string_result(port::extract_text(content.clone())?, "extract_text")
}

/// `lastUserText(messages)` → text of the last user message.
///
/// Port of `lastUserText` (`open-sse/executors/qoder.js`).
pub fn last_user_text(messages: &Value) -> Result<String, String> {
    string_result(port::last_user_text(messages.clone())?, "last_user_text")
}

/// `stableHash(prefix, ...parts)` → hex sha256 string.
///
/// The JS export is variadic (`stableHash(prefix, ...parts)`); the
/// port takes `Option<Vec<Value>>` where the wire encoding always
/// supplies the rest-args array. `parts` maps `None` to the empty
/// rest list.
///
/// Port of `stableHash` (`open-sse/executors/qoder.js`).
pub fn stable_hash(prefix: &Value, parts: Option<&[Value]>) -> Result<String, String> {
    string_result(
        port::stable_hash(prefix.clone(), parts.map(|p| p.to_vec()))?,
        "stable_hash",
    )
}

/// `stableChatRecordId(model, messages, tools, maxTokens)` → stable
/// record id string.
///
/// Port of `stableChatRecordId` (`open-sse/executors/qoder.js`).
pub fn stable_chat_record_id(
    model: &Value,
    messages: &Value,
    tools: &Value,
    max_tokens: &Value,
) -> Result<String, String> {
    string_result(
        port::stable_chat_record_id(
            model.clone(),
            messages.clone(),
            tools.clone(),
            max_tokens.clone(),
        )?,
        "stable_chat_record_id",
    )
}

/// `truncate(s, n)` → truncated string (or `s` itself when within
/// `n`).
///
/// Port of `truncate` (`open-sse/executors/qoder.js`). Returns the
/// raw `Value` because JS may echo back non-string `s`.
pub fn truncate(s: &Value, n: &Value) -> Result<Value, String> {
    port::truncate(s.clone(), n.clone())
}

/// `isBillingBlock(inner)` → whether the inner payload is a billing
/// block.
///
/// Port of `isBillingBlock` (`open-sse/executors/qoder.js`).
pub fn is_billing_block(inner: &Value) -> Result<bool, String> {
    bool_result(port::is_billing_block(inner.clone())?, "is_billing_block")
}
