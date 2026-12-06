//! Claude → OpenAI request translation — real-Rust port, migrated off the rust-anything
//! JS-semantics scaffold. Typed API delegates to the graduated
//! `port::` implementation; `src/wire.rs` + `src/napi.rs` stay
//! behind the non-default `napi-compat` feature. `js-bridge` is a
//! plain dependency (`port.rs` uses `crate::js` helpers).
//!
//! Recorded-case verification: `tests/recorded.rs` replays
//! `cases.jsonl`; `tests/unit.rs` pins corpus-derived expectations.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `claudeToOpenAIRequest(model, body, stream, credentials, opts)`.
pub fn claude_to_open_ai_request(model: &Value, body: &Value, stream: &Value, credentials: &Value, opts: &Value) -> Result<Value, String> {
    port::claude_to_open_ai_request(model.clone(), body.clone(), stream.clone(), credentials.clone(), opts.clone())
}
