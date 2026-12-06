//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `getLinuxCertConfig` selection (`install.js:21`).
pub fn linux_cert_config(existing_dirs: &[&str]) -> Value {
    port::linux_cert_config(existing_dirs)
}

/// `getCertFingerprint` formatting (`install.js:33`) over PEM text.
pub fn cert_fingerprint_from_pem(pem: &str) -> String {
    port::cert_fingerprint_from_pem(pem)
}
