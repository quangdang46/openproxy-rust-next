//! The Rust port of `src/lib/oauth/constants/`.
//!
//! `getOAuthClientMetadata` reads the OS/arch the same way `os.platform()` /
//! `os.arch()` do (see `platform_enum` below). `assertValidAwsRegion` is a pure
//! validator. The module's exported *constants* (CLAUDE_CONFIG, XAI_CONFIG, …)
//! are data assembled from the provider registry at import time and stay
//! JS-side — they are not function exports, so the bridge never listed them.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

/// Port of `getOAuthPlatformEnum` (`src/lib/oauth/constants/oauth.js:12`),
/// inlined: `platform()` → `std::env::consts::OS`, `arch()` arm64 →
/// `std::env::consts::ARCH == "aarch64"`.
///
/// Node `platform()`: "darwin" | "linux" | "win32" | …
/// Node `arch()`: "arm64" on 64-bit ARM (Rust reports "aarch64").
fn platform_enum() -> i64 {
    let os = std::env::consts::OS;
    let is_arm64 = std::env::consts::ARCH == "aarch64";
    match os {
        // macOS
        "macos" => {
            if is_arm64 {
                2
            } else {
                1
            }
        }
        "linux" => {
            if is_arm64 {
                4
            } else {
                3
            }
        }
        "windows" => 5, // Node reports "win32" for every Windows
        _ => 0,
    }
}

/// Port of `getOAuthClientMetadata` (`src/lib/oauth/constants/oauth.js:57`).
pub fn get_o_auth_client_metadata() -> Result<Value, String> {
    // { ideType: 9, platform: getOAuthPlatformEnum(), pluginType: 2 }
    let mut m = Map::new();
    m.insert("ideType".to_string(), Value::from(9));
    m.insert("platform".to_string(), Value::from(platform_enum()));
    m.insert("pluginType".to_string(), Value::from(2));
    Ok(Value::Object(m))
}

/// `/^[a-z]{2}-[a-z]+-\d{1,2}$/` without pulling in a regex engine.
fn is_aws_region(s: &str) -> bool {
    let bytes = s.as_bytes();
    // [a-z]{2}
    if bytes.len() < 5 || !bytes[0].is_ascii_lowercase() || !bytes[1].is_ascii_lowercase() {
        return false;
    }
    let mut i = 2;
    if bytes[i] != b'-' {
        return false;
    }
    i += 1;
    // [a-z]+
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_lowercase() {
        i += 1;
    }
    if i == start {
        return false;
    }
    if i >= bytes.len() || bytes[i] != b'-' {
        return false;
    }
    i += 1;
    // \d{1,2} then end
    let digits = bytes.len() - i;
    if !(1..=2).contains(&digits) {
        return false;
    }
    bytes[i..].iter().all(u8::is_ascii_digit)
}

/// Port of `assertValidAwsRegion` (`src/lib/oauth/constants/oauth.js:74`).
///
/// `typeof region !== "string"` → not a JS string primitive → throw
/// `Error: Invalid region`. On success returns the same string.
pub fn assert_valid_aws_region(region: Value) -> Result<Value, String> {
    let ok = match &region {
        Value::String(s) => is_aws_region(s),
        _ => false,
    };
    if !ok {
        return Err("Error: Invalid region".to_string());
    }
    Ok(region)
}
