// Real-Rust port, migrated off the rust-anything scaffold. Pure
// cores are ported for real in `port::`; IO stays JS (handlers
// returning `js_only` are called out per helper).
// `src/napi.rs` stays behind the non-default `napi-compat`
// feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `DEFAULT_MITM_ROUTER_BASE` (`route.js:19`).
pub const DEFAULT_MITM_ROUTER_BASE: &str = port::DEFAULT_MITM_ROUTER_BASE;
/// `normalizeMitmRouterBaseUrlInput` (`route.js:21`).
pub fn normalize_router_base_url(input: Option<&str>) -> Result<String, String> { port::normalize_router_base_url(input) }
/// `getPassword` (`route.js:40`).
pub fn resolve_password<'a>(provided: Option<&'a str>, cached: Option<&'a str>) -> Option<&'a str> { port::resolve_password(provided, cached) }
/// `requiresSudoPassword` (`route.js:44`).
pub fn requires_sudo_password(is_win: bool, pwd: Option<&str>, sudo_required: bool) -> bool { port::requires_sudo_password(is_win, pwd, sudo_required) }
/// `checkPrivilege` (`route.js:60`).
pub fn check_privilege(is_admin: bool, is_win: bool, sudo_required: bool, pwd: Option<&str>) -> bool { port::check_privilege(is_admin, is_win, sudo_required, pwd) }
/// GET status body (`route.js:73`).
pub fn status_body(running: bool, pid: Option<i64>, cert_exists: bool, cert_trusted: bool, dns_status: &Value, has_cached_password: bool, is_win: bool, needs_sudo_password: bool, is_admin: bool, settings_router_base: Option<&str>) -> Value { port::status_body(running, pid, cert_exists, cert_trusted, dns_status, has_cached_password, is_win, needs_sudo_password, is_admin, settings_router_base) }
/// GET catch body (`route.js:89`).
pub fn fetch_error_body() -> (u16, Value) { port::fetch_error_body() }
/// POST missing-field (`route.js:99`).
pub fn missing_field_body(has_api_key: bool) -> (u16, Value) { port::missing_field_body(has_api_key) }
/// Privilege error (`route.js:106`).
pub fn privilege_error_body(is_win: bool, action: &str) -> (u16, Value) { port::privilege_error_body(is_win, action) }
/// PATCH validation (`route.js:168`).
pub fn patch_verdict(tool: Option<&str>, action: Option<&str>) -> Result<String, (u16, Value)> { port::patch_verdict(tool, action) }
