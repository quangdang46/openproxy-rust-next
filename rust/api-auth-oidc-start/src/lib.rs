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

/// `getPublicOrigin` (`oidc.js:24`) over explicit inputs.
pub fn get_public_origin(
    env_base_url: Option<&str>,
    env_next_public_base_url: Option<&str>,
    forwarded_proto: Option<&str>,
    forwarded_host: Option<&str>,
    host: Option<&str>,
    request_origin: Option<&str>,
    request_protocol: Option<&str>,
) -> Option<String> {
    port::get_public_origin(env_base_url, env_next_public_base_url, forwarded_proto, forwarded_host, host, request_origin, request_protocol)
}

/// Cookie base options (`route.js:36`).
pub fn cookie_options(secure: bool) -> Value {
    port::cookie_options(secure)
}

/// Cookie names set at start (`route.js:44`).
pub const START_COOKIES: &[&str] = port::START_COOKIES;

/// Not-configured redirect (`route.js:15`).
pub fn not_configured_redirect(origin: &str) -> String {
    port::not_configured_redirect(origin)
}

/// Error redirect (`route.js:49`).
pub fn error_redirect(origin: &str, message: Option<&str>) -> String {
    port::error_redirect(origin, message)
}
