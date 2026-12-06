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

/// CORS headers (`route.js:14`).
pub fn cors_headers() -> Value {
    port::cors_headers()
}

/// `_compact` flagging (`route.js:27`).
pub fn flag_compact(body: &Value) -> Value {
    port::flag_compact(body)
}
