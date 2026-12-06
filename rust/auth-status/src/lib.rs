//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;

//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// Response shaping from settings+session (`route.js:13`). The
/// `isOidcConfigured`/`isSamlConfigured` verdicts are computed JS-side.
pub fn shape_auth_status(
    settings: &Value,
    session: Option<&Value>,
    oidc_configured: bool,
    saml_configured: bool,
) -> Value {
    port::shape_auth_status(settings, session, oidc_configured, saml_configured)
}

/// Catch fallback (`route.js:50`).
pub fn shape_auth_status_fallback() -> Value {
    port::shape_auth_status_fallback()
}
