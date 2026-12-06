//! Kiro → OpenAI response translation — real-Rust port of
//! `kiroToOpenAIResponse`
//! (`open-sse/translator/response/kiro-to-openai.js`), migrated off
//! the rust-anything JS-semantics scaffold.
//!
//! Staged contract: `(chunk, state, entropy) -> {response, state}`
//! with an SSE `event:`/`data:` line parser (`:event-type:` /
//! `:content-type:` variants), OpenAI pass-through with toolNameMap
//! name restore, and inlined usage/finish/reasoning/chunk builders.
//! Recorded-case verification: `tests/recorded.rs` replays the
//! 303-case `cases.jsonl` corpus (99 recorded JS throws);
//! `tests/unit.rs` pins corpus-derived expectations.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates):
//! - **`Value` at the boundary**: chunk/state are arbitrary JS values
//!   (array/Map/Set/Date states delegate to `.orig` in the JS
//!   adapter); args/results stay `&Value`/`Value` here, `Err`
//!   carries the JS error message verbatim.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` graduated to the implementation (the
//! typed API delegates to `port::`); `src/wire.rs` + `src/napi.rs`
//! are the N-API/binary-wire transition glue behind the
//! non-default `napi-compat` feature. `js-bridge` stays a plain
//! dependency because `port.rs` uses its JS-semantics helpers.
//! Slated for deletion — see the feature comment in `Cargo.toml`.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `kiroToOpenAIResponse(chunk, state, entropy)` →
/// `{response, state}` staged translation step.
pub fn kiro_to_open_ai_response(
    chunk: &Value,
    state: &Value,
    entropy: &Value,
) -> Result<Value, String> {
    port::kiro_to_open_ai_response(chunk.clone(), state.clone(), entropy.clone())
}
