//! Typed API for `open-sse/executors/browserExecutableCheck.js` — the two
//! pure Playwright error-message classifiers.
//!
//! # Crate layout
//!
//! - The functions below are the supported, typed Rust API (default build).
//!   They delegate to `port`, the verified pure-Rust port engine (kept
//!   compiled unconditionally — it has no napi dependencies; see
//!   `docs/migration/real-crate-migration.md` §6a / the `web-tools`
//!   precedent).
//! - `js`/`utf16` are the wire-marker/UTF-16 helpers `port` needs.
//! - `wire` + `napi` (the `#[napi]` exports and binary wire) exist only
//!   under the non-default `napi-compat` feature — the transition bridge
//!   for `index.cjs` (GOAL.md directive 4).
//!
//! # Domain notes
//!
//! JS `message` is `error.message`-style text. The JS original returns
//! `false` for falsy input and calls `message.toLowerCase()` unconditionally
//! on truthy input — a truthy non-string raises `TypeError`, which is
//! unrepresentable in the `&str` API (documented divergence; real callers
//! pass `Error.message` strings or nothing).
//!
//! `resolveSystemChromeExecutable` (fs/env) and `launchChromiumWithFallback`
//! (Playwright launch + console.warn) stay JS-side (`js_only` in
//! `rust-anything.json`).

// The crate/lib name keeps the source file's camelCase
// (`browserExecutableCheck`) so the built `.node` filename matches
// `index.cjs`; allow the resulting non-snake-case lint on the crate name.
#![allow(non_snake_case)]

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;

#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

fn port_bool(result: Result<Value, String>) -> bool {
    // A `&str` input can never reach the port's TypeError path.
    result
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// `isMissingBrowserExecutable(message)` — true when a Playwright/browser
/// launch error message indicates the browser executable is not installed
/// (`"executable doesn't exist"`, `"ExecutableNotFound"`, `"playwright
/// install"`, or `chromium` + `download`). Matching is on the
/// lowercased message; empty input → `false`.
pub fn is_missing_browser_executable(message: &str) -> bool {
    port_bool(port::is_missing_browser_executable(Value::String(
        message.to_string(),
    )))
}

/// `isMissingDisplay(message)` — true when the error indicates no X
/// display (`xserver`, `x server`, `headed browser without`, `$display`).
/// Matching is on the lowercased message; empty input → `false`.
pub fn is_missing_display(message: &str) -> bool {
    port_bool(port::is_missing_display(Value::String(message.to_string())))
}
