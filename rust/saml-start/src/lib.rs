// Real-Rust port, migrated off the rust-anything scaffold. Pure
// cores are ported for real in `port::`; IO stays JS (a function
// in `port::` returning `js_only` is called out per helper).
// `src/napi.rs` stays behind the non-default `napi-compat`
// feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `trimTrailingSlashes` (`saml.js:57`).
pub fn trim_trailing_slashes(s: &str) -> String {
    port::trim_trailing_slashes(s)
}

/// `getSamlBaseUrl` (`saml.js:61`) over explicit inputs.
pub fn get_saml_base_url(
    settings_base_url: &str,
    env_base_url: Option<&str>,
    env_next_public_base_url: Option<&str>,
    forwarded_proto: Option<&str>,
    forwarded_host: Option<&str>,
    host: Option<&str>,
    request_origin: Option<&str>,
    request_protocol: Option<&str>,
) -> String {
    port::get_saml_base_url(settings_base_url, env_base_url, env_next_public_base_url, forwarded_proto, forwarded_host, host, request_origin, request_protocol)
}

/// Not-configured redirect (`route.js:11`).
pub fn not_configured_redirect(origin: &str) -> String {
    port::not_configured_redirect(origin)
}

/// Error redirect (`route.js:25`).
pub fn error_redirect(origin: &str, message: Option<&str>) -> String {
    port::error_redirect(origin, message)
}

/// `saml_state` cookie options (`route.js:16`).
pub fn state_cookie_options(secure: bool) -> Value {
    port::state_cookie_options(secure)
}
