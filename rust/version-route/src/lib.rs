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

/// `compareVersions(a, b)` (`route.js:33`) — numeric dot-compare
/// over the first three components; returns 1, -1, or 0.
pub fn compare_versions(a: &str, b: &str) -> i32 {
    port::compare_versions(a.to_string(), b.to_string())
}
