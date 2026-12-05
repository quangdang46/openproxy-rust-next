//! OpenCode Zen executor helpers — real-Rust port of the portable
//! export of `open-sse/executors/opencode-zen.js`
//! (`translateSessionId`), migrated off the rust-anything JS-semantics
//! scaffold. Reference behavior: the JS wrapper at
//! `js/9router/open-sse/executors/opencode-zen.js`.
//!
//! `generateSessionId`/`generateRequestId` stay JS-side (`js_only`:
//! `crypto.randomBytes` nondeterminism), as does the
//! `OpenCodeZenExecutor` class (streaming/HTTP).
//!
//! Semantics (mirroring the recorded JS original):
//! - A `sessionId` already matching `/^ses_[0-9a-f]{12}[0-9A-Za-z]{14}$/`
//!   (after JS `trim`) passes through unchanged.
//! - Otherwise the id is derived deterministically:
//!   `sha256("opencode\0${clientTool || "generic"}\0${sessionId || ""}")`
//!   → `ses_<descending-time-hex><14 base62 chars>`.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (220 cases) through the typed
//! API; `tests/unit.rs` covers the domain rules.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`session_id` stays `&Value`** — the JS original accepts any
//!   value (`ToString` coercion + falsy → `""`); `client_tool` is
//!   `Option<&str>` (`{"$undefined":true}`/absent → `None` ≡ JS
//!   `undefined` → `"generic"`).
//! - **Lone-surrogate results** are unrepresentable in `String`; the
//!   port emits them only through the `$utf16` wire marker for inputs
//!   that cannot arrive as plain `Value` strings — surfaced as `Err`.
//! - **Wire markers** (`$undefined`, `$utf16`, `$num`, …) inside
//!   `session_id` are honored by the port exactly like plain JSON;
//!   recorded marker cases replay through the `&Value` boundary.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust (`serde_json`, `sha2`,
//! `js-bridge`-free helpers) and graduated to the implementation —
//! the typed API delegates to `port::` directly. `src/wire.rs` +
//! `src/napi.rs` are the rust-anything N-API/binary-wire transition
//! glue, compiled only under the non-default `napi-compat` feature so
//! `index.cjs` / `open-sse/executors/opencode-zen.js` keep working
//! during the JS→Rust transition. They are slated for deletion — see
//! the feature comment in `Cargo.toml`.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `translateSessionId(sessionId, clientTool)` → the `ses_…` session
/// id (existing valid ids pass through; anything else is derived
/// deterministically from `opencode\0<tool>\0<sessionId>`).
///
/// Port of `translateSessionId`
/// (`open-sse/executors/opencode-zen.js:69`). `client_tool` maps JS
/// `undefined`/falsy-string → `None` → `"generic"`. `Err` carries the
/// JS error message; a `$utf16` marker result (lone surrogates —
/// unrepresentable in `String`) is surfaced as an error rather than
/// silently corrupted.
pub fn translate_session_id(
    session_id: &Value,
    client_tool: Option<&str>,
) -> Result<String, String> {
    let out = port::translate_session_id(session_id.clone(), client_tool.map(str::to_string))?;
    match out {
        Value::String(s) => Ok(s),
        other => Err(format!(
            "translate_session_id: unrepresentable result {other}"
        )),
    }
}
