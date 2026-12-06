// Real-Rust port, migrated off the rust-anything scaffold. Pure
// cores are ported for real in `port::`; IO stays JS (a function
// in `port::` returning `js_only` is called out per helper).
// `src/napi.rs` stays behind the non-default `napi-compat`
// feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// POST input validation (`route.js:15`).
pub fn validate_exchange_input(body: &Value) -> Result<Value, Value> {
    port::validate_exchange_input(body)
}

/// DB connection payload shaping (`route.js:37`).
pub fn build_connection_payload(token_data: &Value, provider: &str, email: Option<&str>, expires_at_ms: i64) -> Value {
    port::build_connection_payload(token_data, provider, email, expires_at_ms)
}

/// Success body (`route.js:53`).
pub fn success_body(connection: &Value) -> Value {
    port::success_body(connection)
}
