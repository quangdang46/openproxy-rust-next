//! Typed API for `open-sse/executors/chatgpt-web/sentinel.js` — the
//! `sentinelHash` FNV-1a + avalanche digest.
//!
//! # Crate layout
//!
//! - [`sentinel_hash`] is the supported, typed Rust API (default
//!   build). `port` stays compiled unconditionally: it is the verified
//!   pure-Rust engine (no napi dependencies) the typed API delegates
//!   to — see `docs/migration/real-crate-migration.md` §6a / the
//!   `web-tools` precedent.
//! - `js`/`utf16` are the wire-marker/UTF-16 helpers `port` needs.
//! - `wire` + `napi` exist only under the non-default `napi-compat`
//!   feature — the transition bridge for `index.cjs` (GOAL.md
//!   directive 4).
//!
//! # Scope
//!
//! The JS module also exports `buildPrepareToken`, `solveProofOfWork`
//! and `fetchSentinelHeaders` — all `js_only` (Math.random/Date/
//! performance.now/crypto.randomUUID/fetch stay JS). [`sentinel_hash`]
//! is the whole pure slice.

#![allow(non_snake_case)]

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;

#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// `sentinelHash` (`open-sse/executors/chatgpt-web/sentinel.js`) — the
/// 32-bit FNV-1a hash with a final avalanche, over the input's UTF-16
/// code units, returned as `(h >>> 0).toString(16).padStart(8, "0")`.
///
/// The typed API takes `&str` for the supported path (a JS string).
/// Non-string inputs follow JS property-read semantics — `null`/
/// `undefined` throw, arrays raise `TypeError: input.charCodeAt is not
/// a function`, plain objects without a numeric `length` hash the
/// empty string — all expressible through
/// [`port::sentinel_hash`], which accepts the wire-`Value` form.
pub fn sentinel_hash(input: &str) -> String {
    port::sentinel_hash(Value::String(input.to_string()))
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}
