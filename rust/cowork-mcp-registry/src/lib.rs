//! Real-Rust port, migrated off the rust-anything JS-semantics
//! scaffold. The typed API below delegates to the graduated pure
//! helpers in `port::`; IO-bound route handlers stay in JS
//! (`js_only` in `rust-anything.json`). `src/napi.rs` (and
//! `src/wire.rs` when present) stay behind the non-default
//! `napi-compat` feature for the JS transition; `js-bridge` is a
//! plain dependency.
pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `isDirectConnect(url)` (`route.js:16`) — pure URL filter.
pub fn is_direct_connect(url: &Value) -> bool {
    port::is_direct_connect(url.clone())
}
