//! Cloudflare-challenge detection — real-Rust port of
//! `isCloudflareChallenge` (`open-sse/services/grokTlsClient.js`),
//! migrated off the rust-anything JS-semantics scaffold.
//!
//! `GrokTlsUnavailableError` (class) and `grokTlsFetch` (wreq-js
//! session + Response) stay `js_only` per `rust-anything.json`.
//! Recorded-case verification: `tests/recorded.rs` replays the
//! 22-case `cases.jsonl` corpus; `tests/unit.rs` pins the domain
//! rules.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates):
//! - **`Value` at the boundary**: `isCloudflareChallenge(text)` is
//!   `typeof text === "string" && /…/i.test(text)`; non-strings yield
//!   `false`. The typed API takes `&Value` and delegates to
//!   `port::is_cloudflare_challenge`, so wire markers and
//!   non-string inputs replay exactly.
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

/// `isCloudflareChallenge(text)` → `true` iff `text` is a string
/// matching `/just a moment|attention required|cf-mitigated/i`.
pub fn is_cloudflare_challenge(text: &Value) -> Result<Value, String> {
    port::is_cloudflare_challenge(text.clone())
}
