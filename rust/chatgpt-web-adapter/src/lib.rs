//! Typed API for `open-sse/executors/chatgpt-web/adapter.js` — the
//! ChatGPT Web clean-room adapter helpers.
//!
//! # Crate layout
//!
//! - The functions below are the supported, typed Rust API (default
//!   build). `port` stays compiled unconditionally: it is the verified
//!   pure-Rust engine (no napi dependencies) the typed API delegates
//!   to — see `docs/migration/real-crate-migration.md` §6a / the
//!   `web-tools` precedent. It builds on two path dependencies kept
//!   at `default-features = false`: `webtools-rs`
//!   (`prepare_tool_messages`) and `chatgpt-web-attachments`
//!   (`port::{is_...,extract_...}`).
//! - `js`/`utf16`/`wire` are the wire-marker/UTF-16 helpers `port`
//!   needs.
//! - `wire` + `napi` exist only under the non-default `napi-compat`
//!   feature — the transition bridge for `index.cjs` (GOAL.md
//!   directive 4).
//!
//! # JS semantics preserved by `port`
//!
//! Every export operates on raw JS values: `normalizeChatGptWeb
//! StorageState` requires a record with `cookies`/`origins` arrays and
//! validates/normalizes `__Host-` cookies; `chatGptWebStorageState
//! FromCookieHeader` trims, strips an optional `Cookie:` prefix,
//! parses `k=v; ...` pairs (or a bare session token); `prepare
//! ChatGptWebBrowserRequest` builds the clean-room prompt/selection/
//! attachments payload from an OpenAI-style body; `resolve
//! ChatGptWebPluginHints` accepts a string (split on `,`/`\n`), an
//! array, or nullish; `readStorageState` reads
//! `credentials.providerSpecificData.storageState` else `apiKey`
//! (JSON string or cookie header). The typed API below takes Rust
//! types for the supported paths; the full JS-value semantics remain
//! in [`port`].

#![allow(non_snake_case)]

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;

#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// `normalizeChatGptWebStorageState` — validates a Playwright-style
/// storage state (`{cookies: [...], origins: [...]}`) and normalizes
/// `__Host-` cookies (leading `.` stripped from `domain`, `path`/`secure`
/// forced). Returns the normalized state document, or the JS error text
/// (`ChatGPT Web browser storage state is invalid`-family messages).
pub fn normalize_chat_gpt_web_storage_state(
    state: &Value,
) -> Result<Value, String> {
    port::normalize_chat_gpt_web_storage_state(state.clone())
}

/// `chatGptWebStorageStateFromCookieHeader` — parses a `Cookie:`
/// header (prefix optional, case-insensitive) or a bare
/// `__Secure-next-auth.session-token` value into a normalized storage
/// state. `raw` is the already-decoded header string; whitespace-only
/// input is the JS `"ChatGPT Web Cookie header is empty"` error.
pub fn chat_gpt_web_storage_state_from_cookie_header(
    raw: &str,
) -> Result<Value, String> {
    port::chat_gpt_web_storage_state_from_cookie_header(Value::String(raw.to_string()))
}

/// `prepareChatGptWebBrowserRequest` — builds the clean-room request
/// payload `{prompt, selection, attachments, hasTools,
/// requestedTools}` from a chat `model` spec and an OpenAI-style
/// `body` (`{messages, tools?, ...}`). Both arguments are JSON
/// documents; non-object bodies produce the JS
/// `"ChatGPT Web clean-room adapter requires an object body"` error.
pub fn prepare_chat_gpt_web_browser_request(
    model: &Value,
    body: &Value,
) -> Result<Value, String> {
    port::prepare_chat_gpt_web_browser_request(model.clone(), body.clone())
}

/// `resolveChatGptWebPluginHints` over a typed hint list: keeps only
/// `plugin:[A-Za-z0-9_-]+` entries, de-duplicated, in first-seen
/// order — the array-input path of the JS original (string splitting
/// on `,`/`\n` and the nullish → `[]` path stay in
/// [`port::resolve_chat_gpt_web_plugin_hints`]).
pub fn plugin_hints(hints: &[String]) -> Vec<String> {
    let input = Value::Array(hints.iter().map(|h| Value::String(h.clone())).collect());
    port::resolve_chat_gpt_web_plugin_hints(input)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect()
}

/// `readStorageState` — resolves the effective storage state from a
/// credentials record: `providerSpecificData.storageState` when
/// present, else `apiKey` interpreted as a JSON storage-state string,
/// a `Cookie:` header, or a bare session token.
pub fn read_storage_state(credentials: &Value) -> Result<Value, String> {
    port::read_storage_state(credentials.clone())
}
