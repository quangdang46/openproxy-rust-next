//! Typed API for `open-sse/executors/chatgpt-web/browserSession.js` —
//! `parseChatGptWebDirectConversation`, the `/f/conversation` SSE body
//! → terminal-result parser.
//!
//! # Crate layout
//!
//! - [`parse_chat_gpt_web_direct_conversation`] is the supported,
//!   typed Rust API (default build). `port` stays compiled
//!   unconditionally: it is the verified pure-Rust engine (no napi
//!   dependencies) the typed API delegates to — see
//!   `docs/migration/real-crate-migration.md` §6a / the `web-tools`
//!   precedent. It drives the typed `chatgpt-web-delta-rs` decoder
//!   (`ChatGptWebDeltaDecoder`), not the scaffold `port` module —
//!   delta's `port`/`napi` stay behind its own `napi-compat` feature.
//! - `js`/`utf16` are the wire-marker/UTF-16 helpers `port` needs.
//! - `wire` + `napi` exist only under the non-default `napi-compat`
//!   feature — the transition bridge for `index.cjs` (GOAL.md
//!   directive 4).
//!
//! # Scope
//!
//! `PlaywrightChatGptWebBrowserSession` (class) and
//! `runChatGptWebBrowserTurn` (timers + Playwright IO) stay JS
//! (`js_only`). [`parse_chat_gpt_web_direct_conversation`] is the
//! whole pure slice.
//!
//! # Caveats
//!
//! - The SSE text crosses UTF-16 → `&str` via `from_utf16_lossy`:
//!   lone surrogates become U+FFFD (the typed delta parser takes
//!   `&str`).
//! - The typed API takes `&str`; the JS original's non-string /
//!   empty-input TypeError paths (`"ChatGPT Web direct conversation
//!   returned an empty stream"`) are still reachable through
//!   [`port::parse_chat_gpt_web_direct_conversation`], which accepts
//!   the wire-`Value` form.

#![allow(non_snake_case)]

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;

#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// `parseChatGptWebDirectConversation`
/// (`open-sse/executors/chatgpt-web/browserSession.js`) — parses a
/// direct `/f/conversation` SSE body through the delta decoder and
/// returns the terminal result document (`{...result, conversationId,
/// turnExchangeId}`), or the `terminalResult` fallback.
///
/// Errors carry the JS error text verbatim (`ChatGPT Web direct
/// conversation returned an empty stream`,
/// `ChatGPT Web assistant document is incomplete (...)`, decoder
/// ingest errors).
pub fn parse_chat_gpt_web_direct_conversation(sse_text: &str) -> Result<Value, String> {
    port::parse_chat_gpt_web_direct_conversation(Value::String(sse_text.to_string()))
}
