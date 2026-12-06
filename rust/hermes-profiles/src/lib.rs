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

/// `IDENTITY_FILES` (`hermesProfiles.js:42`).
pub const IDENTITY_FILES: &[&str] = port::IDENTITY_FILES;

/// `PROFILE_NAME_RE` verdict (`hermesProfiles.js:41`).
pub fn is_valid_profile_name(name: &str) -> bool {
    port::is_valid_profile_name(name)
}

/// Identity-file presence (`hermesProfiles.js` `isProfileHome`).
pub fn has_identity_file(entries: &[String]) -> bool {
    port::has_identity_file(entries)
}

/// Error body (`hermes-profiles/route.js:16`).
pub fn error_body() -> Value {
    port::error_body()
}
