//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `getCandidatePaths()` (`route.js:25`).
pub fn candidate_paths(home: &str, platform: &str, appdata: Option<&str>) -> Vec<String> {
    port::candidate_paths(home, platform, appdata)
}

/// Not-found body (`route.js:67`).
pub fn not_found_body(candidates: &[String]) -> Value {
    port::not_found_body(candidates)
}

/// auth.json response shaping (`route.js:85`).
pub fn shape_found_response(auth: &Value, source: &str, pass_token: Option<&Value>) -> Value {
    port::shape_found_response(auth, source, pass_token)
}

/// Invalid-JSON body (`route.js:79`).
pub fn invalid_json_body() -> Value {
    port::invalid_json_body()
}
