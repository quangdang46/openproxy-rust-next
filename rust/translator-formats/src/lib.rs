//! Request-format detection by endpoint — `detectFormatByEndpoint`.
//!
//! Real-Rust port of 9router `open-sse/translator/formats.js`, migrated
//! off the rust-anything JS-semantics scaffold. Reference behavior:
//! `js/9router/open-sse/translator/formats.js` (which delegates to this
//! crate's `napi-compat` bridge).
//!
//! Semantics (`formats.js:22`):
//! 1. `pathname.includes("/v1/responses")` → `"openai-responses"`
//! 2. `pathname.includes("/v1/messages")` → `"claude"`
//! 3. `pathname.includes("/v1/chat/completions")` **and**
//!    `Array.isArray(body?.input)` → `"openai"`
//! 4. otherwise `null` (caller falls back to body-based detection).
//!
//! The only production caller is `src/sse/handlers/chat.js:345`, which
//! passes `new URL(request.url).pathname` (always a string) and the
//! parsed JSON body.
//!
//! API boundary: `pathname: &str` and `body: &serde_json::Value` (the
//! request body genuinely is arbitrary JSON; only `body.input`'s
//! array-ness is read).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (88 cases) through the typed API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`pathname` must be a string.** JS also accepts arrays
//!   (`includes` = element equality, *not* join) and Buffers; those
//!   shapes are unrepresentable in `&str`. Real callers always pass
//!   `URL.pathname`.
//! - **Non-string `pathname` JS throws** (`null`/`undefined` →
//!   `TypeError` on `.includes`; numbers/bools/plain objects →
//!   `TypeError: pathname.includes is not a function`). The typed API
//!   cannot throw — unrepresentable inputs are the caller's problem.
//! - **`body.input` array check on plain JSON.** Wire markers
//!   (`$utf16`, …) and `undefined` are unrepresentable; `body?.input`
//!   on non-plain-objects yields `None` → not an array, matching the
//!   port.
//! - **Recorded corpus is all-negative.** Every recorded `ok` is `null`
//!   (fuzz inputs never contain the endpoint needles); positive paths
//!   are covered by `tests/unit.rs`.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/translator/formats.js` keep working during the
//! JS→Rust transition. Slated for deletion — see `Cargo.toml`.

use serde_json::Value;

/// The format identifiers `detectFormatByEndpoint` can return — a subset
/// of `FORMATS` in `formats.js`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DetectedFormat {
    /// `"openai"` — `/v1/chat/completions` with an array `body.input`.
    Openai,
    /// `"openai-responses"` — any path containing `/v1/responses`.
    OpenaiResponses,
    /// `"claude"` — any path containing `/v1/messages`.
    Claude,
}

impl DetectedFormat {
    /// The `FORMATS` string value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Openai => "openai",
            Self::OpenaiResponses => "openai-responses",
            Self::Claude => "claude",
        }
    }
}

/// Port of `detectFormatByEndpoint` (`open-sse/translator/formats.js:22`).
///
/// `pathname` is the request URL's pathname; `body` is the parsed request
/// JSON (only `body.input`'s array-ness is consulted). Returns `None`
/// when no endpoint rule matches — the JS `null` fall-through.
pub fn detect_format_by_endpoint(pathname: &str, body: &Value) -> Option<DetectedFormat> {
    if pathname.contains("/v1/responses") {
        return Some(DetectedFormat::OpenaiResponses);
    }
    if pathname.contains("/v1/messages") {
        return Some(DetectedFormat::Claude);
    }
    if pathname.contains("/v1/chat/completions")
        && body.get("input").is_some_and(Value::is_array)
    {
        return Some(DetectedFormat::Openai);
    }
    None
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
