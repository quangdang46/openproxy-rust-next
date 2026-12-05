//! Typed API for `open-sse/executors/chatgpt-web/imageGenHttp.js` — the
//! `cookieHeader` cookie-jar → `Cookie` header serializer.
//!
//! # Crate layout
//!
//! - [`cookie_header`] is the supported, typed Rust API (default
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
//! `generateChatGptWebImageHttp` is fetch/IO bound and stays JS
//! (`js_only`). [`cookie_header`] is the whole pure slice.
//!
//! # JS semantics preserved by `port`
//!
//! The original reads `storageState?.cookies`, requires each entry's
//! `name` to be JS-truthy (any type, coerced through the template
//! literal's `String()`) and `value` to be `typeof === "string"`,
//! then joins `name=value` pairs with `"; "`. The typed API takes
//! already-typed `(name, value)` pairs — the coercion/filtering
//! semantics remain available through
//! [`port::cookie_header`], which accepts the wire-`Value` form.

#![allow(non_snake_case)]

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;

#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// One cookie entry for [`cookie_header`]: `name` is emitted as-is
/// (the JS original coerces it through `String()`; a Rust `String` is
/// already a string) and `value` must be a string in JS — the typed
/// API only accepts strings, so both fields are `String`.
///
/// Returns the `Cookie` header value: `name=value` pairs joined with
/// `"; "`, or `""` when there are no cookies. In JS the
/// `storageState?.cookies` guard also skips non-array `cookies` —
/// passing an empty slice produces the same `""`.
pub fn cookie_header(cookies: &[(String, String)]) -> String {
    cookies
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Wire-`Value` form of [`cookie_header`] for callers that still hold
/// the JS storage-state shape: delegates to the verified
/// [`port::cookie_header`] so truthiness/`typeof` filtering matches
/// the original exactly.
pub fn cookie_header_from_value(storage_state: &Value) -> Result<String, String> {
    port::cookie_header(storage_state.clone()).map(|v| {
        crate::js::string_units(&v)
            .map(|u| String::from_utf16_lossy(&u))
            .unwrap_or_default()
    })
}
