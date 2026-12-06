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

/// `SESSION_COOKIE` (`mimoLoginSession.js:22`).
pub const SESSION_COOKIE: &str = port::SESSION_COOKIE;

/// Poll verdict (`route.js:14`).
pub fn poll_verdict(query_state: Option<&str>, sess: Option<&Value>, identity: Option<&Value>) -> (u16, Value) {
    port::poll_verdict(query_state, sess, identity)
}
