//! Web-cookie auth helpers — `open-sse/utils/webCookieAuth.js`.
//!
//! Real-Rust port migrated off the rust-anything JS-semantics
//! scaffold. Cookie-input normalization for web-cookie providers:
//! bare value, `name=value`, full DevTools `Cookie` header, or
//! cookie-editor JSON → normalized `Cookie` header / extracted
//! values / Playwright cookie objects.
//!
//! Exports (all `&Value`-in / `Value`-out, JS coercion semantics
//! preserved by the port):
//!
//! - [`strip_cookie_input_prefix`] — strip `Bearer `/`Cookie: `
//!   prefixes and trim.
//! - [`parse_json_cookies_to_header`] — cookie-editor JSON array or
//!   `{cookies: [...]}` → `"a=1; b=2"` (`null` when input isn't
//!   cookie JSON).
//! - [`normalize_cookie_header_input`] — full normalize: strip
//!   prefixes, parse JSON cookies, reject malformed JSON.
//! - [`normalize_session_cookie_header`] — normalize + ensure a
//!   `name=` prefix for the session cookie.
//! - [`to_playwright_cookies`] — `"a=1; b=2"` → Playwright cookie
//!   objects `{name, value, domain, path, ...}`.
//! - [`extract_cookie_value`] — pull one cookie's value out of a
//!   header/blob.
//! - [`build_grok_cookie_header`] — Grok-specific: `sso` plus
//!   `sso-rw`/`cf_clearance`/`__cf_bm` when present.
//! - [`normalize_session_cookie_headers`] — iterate `rawValues`
//!   (array/string code points/…) and normalize each.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (484 cases);
//! `tests/unit.rs` covers each export.
//!
//! Documented divergences from the JS original
//! (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Args are `&Value`** — JS coerces/throws per value type
//!   (`(rawValue || "").trim is not a function`, `rawValues is not
//!   iterable`, …); the port reproduces those errors as `Err(String)`
//!   carrying the JS message.
//! - **Wire markers** (`$undefined`, `$utf16`, `$num`, …) are honored
//!   by the port exactly like plain JSON.
//! - **Errors are `String`s** with the JS message (no `TypeError:`
//!   prefix added — the port emits V8-style messages verbatim).
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust (`serde_json` + `js-bridge`)
//! and graduated to the implementation. `src/wire.rs` + `src/napi.rs`
//! are the rust-anything N-API/binary-wire transition glue, compiled
//! only under the non-default `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/utils/webCookieAuth.js` keep working during
//! the JS→Rust transition. They are slated for deletion — see the
//! feature comment in `Cargo.toml`.

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// `stripCookieInputPrefix(rawValue)`.
pub fn strip_cookie_input_prefix(raw_value: &Value) -> Result<Value, String> {
    port::strip_cookie_input_prefix(raw_value.clone())
}

/// `parseJsonCookiesToHeader(rawValue)` — `Value::Null` for the JS
/// `null` result.
pub fn parse_json_cookies_to_header(raw_value: &Value) -> Result<Value, String> {
    port::parse_json_cookies_to_header(raw_value.clone())
}

/// `normalizeCookieHeaderInput(rawValue)`.
pub fn normalize_cookie_header_input(raw_value: &Value) -> Result<Value, String> {
    port::normalize_cookie_header_input(raw_value.clone())
}

/// `normalizeSessionCookieHeader(rawValue, defaultCookieName)`.
pub fn normalize_session_cookie_header(
    raw_value: &Value,
    default_cookie_name: &Value,
) -> Result<Value, String> {
    port::normalize_session_cookie_header(raw_value.clone(), default_cookie_name.clone())
}

/// `toPlaywrightCookies(rawValue, defaultDomain)`.
pub fn to_playwright_cookies(
    raw_value: &Value,
    default_domain: &Value,
) -> Result<Value, String> {
    port::to_playwright_cookies(raw_value.clone(), default_domain.clone())
}

/// `extractCookieValue(rawValue, cookieName)`.
pub fn extract_cookie_value(raw_value: &Value, cookie_name: &Value) -> Result<Value, String> {
    port::extract_cookie_value(raw_value.clone(), cookie_name.clone())
}

/// `buildGrokCookieHeader(rawValue)`.
pub fn build_grok_cookie_header(raw_value: &Value) -> Result<Value, String> {
    port::build_grok_cookie_header(raw_value.clone())
}

/// `normalizeSessionCookieHeaders(rawValues, defaultCookieName)`.
pub fn normalize_session_cookie_headers(
    raw_values: &Value,
    default_cookie_name: &Value,
) -> Result<Value, String> {
    port::normalize_session_cookie_headers(raw_values.clone(), default_cookie_name.clone())
}
