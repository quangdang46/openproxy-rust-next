// Real-Rust port, migrated off the rust-anything scaffold. Pure
// cores are ported for real in `port::`; IO stays JS (handlers
// returning `js_only` are called out per helper).
// `src/napi.rs` stays behind the non-default `napi-compat`
// feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// UA strings (`route.js:19`).
pub const API_UA: &str = port::API_UA;
pub const SSO_UA: &str = port::SSO_UA;
/// Local proxy ports (`route.js:22`).
pub const LOCAL_PROXY_PORTS: &[i64] = port::LOCAL_PROXY_PORTS;
/// `SESSION_TTL_MS` (`mimoLoginSession.js:23`).
pub const SESSION_TTL_MS: i64 = port::SESSION_TTL_MS;
/// `SESSION_COOKIE` (`mimoLoginSession.js:22`).
pub const SESSION_COOKIE: &str = port::SESSION_COOKIE;
/// Region selection (`route.js:73`).
pub fn select_region(body_region: Option<&str>) -> String { port::select_region(body_region) }
/// Egress selection (`route.js:87`).
pub fn select_egress(region: &str, probed: Option<&str>) -> (Option<String>, &'static str) { port::select_egress(region, probed) }
/// Egress log masking (`route.js:125`).
pub fn mask_egress(egress: Option<&str>) -> String { port::mask_egress(egress) }
/// Hop-1 502 (`route.js:100`).
pub fn unexpected_me_body(status: i64) -> (u16, Value) { port::unexpected_me_body(status) }
/// Hop-2 502 (`route.js:111`).
pub fn unexpected_login_body(status: i64) -> (u16, Value) { port::unexpected_login_body(status) }
/// Success body (`route.js:128`).
pub fn success_body(state: &str, page_url: &str, region: &str) -> Value { port::success_body(state, page_url, region) }
/// Cookie options (`route.js:129`).
pub fn session_cookie_options() -> Value { port::session_cookie_options() }
/// Catch body (`route.js:138`).
pub fn error_body(message: Option<&str>) -> (u16, Value) { port::error_body(message) }
