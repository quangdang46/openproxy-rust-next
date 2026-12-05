//! CLI hook helpers — real-Rust port of the portable export of
//! `cli/hooks/sqliteRuntime.js` (`summarizeNpmError`), migrated off the
//! rust-anything JS-semantics scaffold. Reference behavior: the JS
//! original at `js/9router/cli/hooks/sqliteRuntime.js`.
//!
//! Only `summarizeNpmError` is portable: every other export of the
//! `hooks/` unit touches the filesystem, `child_process`, the network,
//! `process.env`/`os.homedir()`, or `console` output, so it stays
//! JS-side (`js_only` in rust-anything.json).
//!
//! Semantics (mirroring the recorded JS original):
//! - `stderr` defaults to `""`; the summary is the first match of the
//!   ordered regex table (network → permission → disk → build tools →
//!   version-not-found), else the last non-empty `\n`-separated line
//!   trimmed with JS whitespace, truncated to 200 UTF-16 code units,
//!   else `"Unknown error"`.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (211 cases) through
//! [`summarize_npm_error`]; `tests/unit.rs` covers the domain rules.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Input is `Option<&str>`** — JS callers may pass any value and
//!   rely on `String(stderr)` coercion / napi boundary errors; the
//!   typed API accepts only `str`/`None` (≡ JS `undefined` → `""`).
//! - **Lone-surrogate results** are unrepresentable in `String`; the
//!   port emits them only through the `$utf16` wire marker for inputs
//!   that cannot arrive as `&str`.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust (`serde_json`, `regex`,
//! `js-bridge`-free helpers) and graduated to the implementation —
//! the typed API delegates to `port::` directly. `src/wire.rs` +
//! `src/napi.rs` are the rust-anything N-API/binary-wire transition
//! glue, compiled only under the non-default `napi-compat` feature so
//! `index.cjs` / `cli/hooks/sqliteRuntime.js` keep working during the
//! JS→Rust transition. They are slated for deletion — see the feature
//! comment in `Cargo.toml`.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `summarizeNpmError(stderr = "")` → the one-line npm-error summary.
///
/// Port of `summarizeNpmError` (`cli/hooks/sqliteRuntime.js:85`).
/// `None` maps to JS `undefined` → the `""` default. The port always
/// returns a string; the `Result` preserves its error channel
/// (regex compilation — unreachable in practice).
pub fn summarize_npm_error(stderr: Option<&str>) -> Result<String, String> {
    let out = port::summarize_npm_error(stderr.map(str::to_string))?;
    match out {
        Value::String(s) => Ok(s),
        // The port only ever produces `Value::String`; any other shape
        // would be a port bug, surfaced as an error rather than panic.
        other => Err(format!("summarize_npm_error: unexpected result {other}")),
    }
}
