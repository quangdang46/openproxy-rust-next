//! OAuth constants helpers — real-Rust port of the two function exports
//! of `src/lib/oauth/constants/` (`getOAuthClientMetadata`,
//! `assertValidAwsRegion`), migrated off the rust-anything JS-semantics
//! scaffold. Reference behavior: the JS wrapper at
//! `js/9router/src/lib/oauth/constants/oauth.js`.
//!
//! The module's exported *constants* (CLAUDE_CONFIG, XAI_CONFIG, …) are
//! data assembled from the provider registry at import time and stay
//! JS-side — they are not function exports, so the bridge never listed
//! them.
//!
//! Semantics (mirroring the recorded JS original):
//! - [`oauth_client_metadata`] — `{ ideType: 9, platform:
//!   getOAuthPlatformEnum(), pluginType: 2 }` where the platform enum
//!   reads `os.platform()`/`os.arch()` (`macos`+arm64→2, `macos`→1,
//!   `linux`+arm64→4, `linux`→3, `windows`→5, else→0).
//! - [`assert_valid_aws_region`] — `region` must match
//!   `/^[a-z]{2}-[a-z]+-\d{1,2}$/`; JS throws `Error("Invalid region")`
//!   for non-strings and non-matching strings alike and returns the
//!   region on success.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (30 cases) through the typed
//! API; `tests/unit.rs` covers the domain rules.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Non-string `region`** throws in JS; `&str` cannot express it —
//!   recorded non-string cases are skipped (the typed contract only
//!   admits strings, for which the JS result is identical).
//! - **`platform` is host-dependent** — the recorded
//!   `getOAuthClientMetadata` case captured the recording machine's
//!   enum (macOS arm64 → 2); the replay asserts the structural fields
//!   and that `platform` is a valid enum value on the host.
//! - **Error text** is `"Invalid region"` (the JS `Error.message`;
//!   the compat port emits `"Error: Invalid region"` which the JS
//!   wrapper strips — see `oauth.js:81`).
//!
//! ## Transition artifacts
//!
//! `src/{js,port}.rs` are pure Rust (`serde_json` only) and graduated
//! to the implementation — the typed API delegates to `port::`
//! directly. `src/wire.rs` + `src/napi.rs` are the rust-anything
//! N-API/binary-wire transition glue, compiled only under the
//! non-default `napi-compat` feature so `index.cjs` /
//! `src/lib/oauth/constants/oauth.js` keep working during the
//! JS→Rust transition. They are slated for deletion — see the feature
//! comment in `Cargo.toml`.

pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// The `platform` field of [`OAuthClientMetadata`] — the JS
/// `getOAuthPlatformEnum()` result (`os.platform()` × `os.arch()`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i64)]
pub enum OAuthPlatform {
    /// `platform()`/`arch()` pair the JS `default` arm maps to 0.
    Unknown = 0,
    /// macOS on Intel (`darwin` + non-arm64 `arch()`).
    MacX64 = 1,
    /// macOS on Apple Silicon (`darwin` + `arch() === "arm64"`).
    MacArm64 = 2,
    /// Linux on x64/other (`linux` + non-arm64 `arch()`).
    Linux = 3,
    /// Linux on ARM64 (`linux` + `arch() === "arm64"`).
    LinuxArm64 = 4,
    /// Windows (`win32`; Rust reports `"windows"`).
    Windows = 5,
}

impl OAuthPlatform {
    /// The numeric enum value the JS metadata object carries.
    pub fn code(self) -> i64 {
        self as i64
    }

    fn from_code(code: i64) -> Option<Self> {
        Some(match code {
            0 => Self::Unknown,
            1 => Self::MacX64,
            2 => Self::MacArm64,
            3 => Self::Linux,
            4 => Self::LinuxArm64,
            5 => Self::Windows,
            _ => return None,
        })
    }
}

/// `{ ideType, platform, pluginType }` — the object
/// `getOAuthClientMetadata()` returns in JS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OAuthClientMetadata {
    /// Always 9 in the JS original (`ideType: 9`).
    pub ide_type: i64,
    /// `getOAuthPlatformEnum()` for the host this binary runs on.
    pub platform: OAuthPlatform,
    /// Always 2 in the JS original (`pluginType: 2`).
    pub plugin_type: i64,
}

/// `getOAuthClientMetadata()` → the Kiro client-metadata object.
///
/// Port of `getOAuthClientMetadata`
/// (`src/lib/oauth/constants/oauth.js:62` via the Rust port at
/// `port::get_o_auth_client_metadata`). The JS original returns a plain
/// object; the typed API decodes the port's `Value` into
/// [`OAuthClientMetadata`].
pub fn oauth_client_metadata() -> Result<OAuthClientMetadata, String> {
    let out = port::get_o_auth_client_metadata()?;
    let Value::Object(m) = out else {
        return Err("oauth_client_metadata: port returned a non-object".to_string());
    };
    let ide_type = m
        .get("ideType")
        .and_then(Value::as_i64)
        .ok_or_else(|| "oauth_client_metadata: missing/non-numeric ideType".to_string())?;
    let plugin_type = m
        .get("pluginType")
        .and_then(Value::as_i64)
        .ok_or_else(|| "oauth_client_metadata: missing/non-numeric pluginType".to_string())?;
    let platform_code = m
        .get("platform")
        .and_then(Value::as_i64)
        .ok_or_else(|| "oauth_client_metadata: missing/non-numeric platform".to_string())?;
    let platform = OAuthPlatform::from_code(platform_code)
        .ok_or_else(|| format!("oauth_client_metadata: unknown platform code {platform_code}"))?;
    Ok(OAuthClientMetadata {
        ide_type,
        platform,
        plugin_type,
    })
}

/// `assertValidAwsRegion(region)` → `Ok(region)` when
/// `region` matches `/^[a-z]{2}-[a-z]+-\d{1,2}$/`, else
/// `Err("Invalid region")` — the JS `Error.message` (the JS wrapper
/// strips the port's `"Error: "` prefix; see `oauth.js:81`).
///
/// Port of `assertValidAwsRegion`
/// (`src/lib/oauth/constants/oauth.js:81`). JS throws the same error
/// for non-string input; `&str` cannot express that case (documented
/// divergence).
pub fn assert_valid_aws_region(region: &str) -> Result<&str, String> {
    port::assert_valid_aws_region(Value::String(region.to_string()))
        .map(|_| region)
        .map_err(|e| {
            // The port emits "Error: Invalid region"; the JS-visible
            // `Error.message` is "Invalid region".
            e.strip_prefix("Error: ")
                .unwrap_or(e.as_str())
                .to_string()
        })
}
