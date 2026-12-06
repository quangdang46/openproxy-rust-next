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

/// Production-only gate (`route.js:5`).
pub fn update_gate(node_env: &str) -> Result<(), (u16, Value)> {
    port::update_gate(node_env)
}

/// Success body (`route.js:17`).
pub fn success_body() -> Value {
    port::success_body()
}
