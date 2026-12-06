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

/// `CLI_TOKEN_HEADER` (`client.js:16`).
pub const CLI_TOKEN_HEADER: &str = port::CLI_TOKEN_HEADER;
/// `CLI_TOKEN_SALT` (`client.js:17`).
pub const CLI_TOKEN_SALT: &str = port::CLI_TOKEN_SALT;
/// `APP_NAME` (`client.js:18`).
pub const APP_NAME: &str = port::APP_NAME;
/// Request timeout (`client.js:165`).
pub const REQUEST_TIMEOUT_MS: i64 = port::REQUEST_TIMEOUT_MS;
/// `DEFAULT_CONFIG` (`client.js:10`).
pub fn default_config() -> Value { port::default_config() }
/// `configure` merge (`client.js:75`).
pub fn configure(base: &Value, options: &Value) -> Value { port::configure(base, options) }
/// Token input (`client.js:64`).
pub fn token_input(raw_machine_id: &str, secret: &str) -> String { port::token_input(raw_machine_id, secret) }
/// Transport pick (`client.js:92`).
pub fn is_https(protocol: &str) -> bool { port::is_https(protocol) }
/// Body-carrying methods (`client.js:101`).
pub fn has_body(method: &str, body: Option<&Value>) -> bool { port::has_body(method, body) }
/// Request options (`client.js:94`).
pub fn request_options(config: &Value, method: &str, path: &str, token: &str) -> Value { port::request_options(config, method, path, token) }
/// Response shaping (`client.js:118`).
pub fn shape_response(status_code: i64, parsed: &Value) -> Value { port::shape_response(status_code, parsed) }
/// Parse-error verdict (`client.js:135`).
pub fn parse_error_body(message: &str) -> Value { port::parse_error_body(message) }
/// Network-error verdict (`client.js:144`).
pub fn network_error_body(message: &str) -> Value { port::network_error_body(message) }
/// Timeout verdict (`client.js:151`).
pub fn timeout_body() -> Value { port::timeout_body() }
