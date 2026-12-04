//! Typed API for `cli/src/cli/commands/xaiVideo.js` — the `sanitizeText`
//! Bearer-token redaction helper.
//!
//! # Crate layout
//!
//! - [`sanitize_text`] is the supported, typed Rust API (default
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
//! The JS module also exports `pollUntilDone` (http.request + timers),
//! `downloadToFile` (https/http streams + fs) and `imageInputToUrl`
//! (fs.readFileSync + base64) — all `js_only` (I/O stays JS), as are
//! `run`/`parseArgs`. [`sanitize_text`] is the whole pure slice.

#![allow(non_snake_case)]

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;

#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// `sanitizeText` (`cli/src/cli/commands/xaiVideo.js`) — replaces every
/// `/Bearer\s+[A-Za-z0-9._~+/=-]{8,}/gi` match with
/// `"Bearer [redacted]"`.
///
/// The JS original coerces `String(text ?? "")` first; the typed API
/// takes `&str` for the supported path. Non-string coercions
/// (`null`/`undefined` → `""`, objects → `"[object Object]"`, arrays →
/// `","`-join) are JS-semantics concerns covered by the recorded
/// replay and stay expressible through [`port::sanitize_text`], which
/// accepts the wire-`Value` form.
pub fn sanitize_text(text: &str) -> String {
    port::sanitize_text(Value::String(text.to_string()))
        .ok()
        .and_then(|v| crate::js::string_units(&v))
        .map(|u| String::from_utf16_lossy(&u))
        .unwrap_or_default()
}
