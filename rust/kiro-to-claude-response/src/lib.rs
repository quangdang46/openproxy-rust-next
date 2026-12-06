//! Kiro → Claude response translation — real-Rust port, migrated off the rust-anything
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

/// `kiroToClaudeResponse(chunk, state, entropy)`.
pub fn kiro_to_claude_response(chunk: &Value, state: &Value, entropy: &Value) -> Result<Value, String> {
    port::kiro_to_claude_response(chunk.clone(), state.clone(), entropy.clone())
}

/// `kiroToClaudeNonStreaming(data, entropy)`.
pub fn kiro_to_claude_non_streaming(data: &Value, entropy: &Value) -> Result<Value, String> {
    port::kiro_to_claude_non_streaming(data.clone(), entropy.clone())
}
