//! Auth library helpers (OIDC/SAML/dashboard) — real-Rust port, migrated off the rust-anything
//! JS-semantics scaffold. Typed API delegates to the graduated
//! `port::` implementation; `src/wire.rs` + `src/napi.rs` stay
//! behind the non-default `napi-compat` feature. `js-bridge` is a
//! plain dependency (`port.rs` uses `crate::js` helpers).
//! Rate-limit helpers `checkLock`/`recordFail` operate on a mutable
//! cookie-store `Value` and have no recorded corpus rows; they stay
//! available via `port::`/`napi-compat`.

//! Recorded-case verification: `tests/recorded.rs` replays
//! `cases.jsonl`; `tests/unit.rs` pins corpus-derived expectations.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `isOidcConfigured(settings)`.
pub fn is_oidc_configured(settings: &Value) -> Result<Value, String> {
    port::is_oidc_configured(settings.clone())
}

/// `buildOidcAuthorizationUrl(arg0)`.
pub fn build_oidc_authorization_url(arg0: &Value) -> Result<Value, String> {
    port::build_oidc_authorization_url(arg0.clone())
}

/// `pickOidcDisplayName(payload)`.
pub fn pick_oidc_display_name(payload: &Value) -> Result<Value, String> {
    port::pick_oidc_display_name(payload.clone())
}

/// `pickOidcEmail(payload)`.
pub fn pick_oidc_email(payload: &Value) -> Result<Value, String> {
    port::pick_oidc_email(payload.clone())
}

/// `formatX509Certificate(certStr)`.
pub fn format_x509_certificate(cert_str: String) -> Result<String, String> {
    port::format_x509_certificate(cert_str)
}

/// `isSamlConfigured(settings)`.
pub fn is_saml_configured(settings: &Value) -> Result<bool, String> {
    port::is_saml_configured(settings.clone())
}

/// `pickSamlEmail(profile, settings)`.
pub fn pick_saml_email(profile: &Value, settings: &Value) -> Result<Value, String> {
    port::pick_saml_email(profile.clone(), settings.clone())
}

/// `pickSamlDisplayName(profile, settings)`.
pub fn pick_saml_display_name(profile: &Value, settings: &Value) -> Result<Value, String> {
    port::pick_saml_display_name(profile.clone(), settings.clone())
}

/// `createSamlInstance(settings, origin)` — no corpus rows; via `port::`.
pub fn create_saml_instance(settings: &Value, origin: &Value) -> Result<Value, String> {
    port::create_saml_instance(settings.clone(), origin.clone())
}

/// `generateSamlMetadata(origin, settings)` — no corpus rows; via `port::`.
pub fn generate_saml_metadata(origin: String, settings: &Value) -> Result<String, String> {
    port::generate_saml_metadata(origin, settings.clone())
}
