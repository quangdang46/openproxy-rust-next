//! Real-Rust port, migrated off the rust-anything JS-semantics
//! scaffold. The typed API below delegates to the graduated pure
//! helpers in `port::`; IO-bound route handlers stay in JS
//! (`js_only` in `rust-anything.json`). `src/napi.rs` (and
//! `src/wire.rs` when present) stay behind the non-default
//! `napi-compat` feature for the JS transition; `js-bridge` is a
//! plain dependency.
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `messageTurns(messages)` — per-message text turns.
pub fn message_turns(messages: &Value) -> Result<Value, String> {
    port::message_turns(messages)
}

/// `flattenMessages(messages)` — flattened prompt + extracted images.
pub fn flatten_messages(messages: &Value) -> Result<Value, String> {
    port::flatten_messages(messages)
}
