//! Stream-Helpers — real Rust port of `open-sse/utils/streamHelpers.js`.
//!
//! SSE stream helpers: `parseSseLine`, `hasValuableContent`, tool-call id repair (`ensureStreamToolCallIds(Edits)`, `fixInvalidId(Edits)`), `formatSse`, `buildStreamErrorBytes`.
//!
//! Typed API: exports take and return `serde_json::Value` — the payloads
//! are arbitrary JSON whose shape varies by provider/format, so the
//! wire boundary is `Value` passthrough (same convention as
//! `responsesapi-rs` / `usagetracking-rs`). Functions return
//! `Result<Value, String>` where the JS original could throw
//! (`TypeError`, `SyntaxError`, …) — representable here as `Err`.
//!
//! JS-semantics helpers (`is_undefined`, `as_number`, `string_units`,
//! `number_to_string`, …) come from the pure-Rust `js-bridge` crate via
//! `src/js.rs`. Wire-marker objects (`$undefined`,
//! `$utf16`, `$num`, `$bytes`, …) — an `napi-compat` encoding artifact —
//! are still recognized by those helpers; recorded cases containing
//! them are skipped or replayed verbatim depending on whether `port`
//! round-trips them (see `tests/recorded.rs`, 614 cases).
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Marker objects are interpreted** where the port helpers look for
//!   them; real payloads never contain `$`-prefixed single-key
//!   objects.
//! - **`buildStreamErrorBytes` returns `{{"$bytes": [...]}}`** — the JS original returns a `Uint8Array`; the marker object is the established wire encoding for byte arrays.

//! ## Transition artifacts
//!
//! `src/{utf16,wire}.rs` + `src/napi.rs` are the rust-anything
//! scaffold, compiled only under the non-default `napi-compat` feature
//! so `index.cjs` / the JS wrapper keep working during the JS→Rust
//! transition. They are slated for deletion — see `Cargo.toml`.

// `js` + `port` are the real implementation: pure Rust
// (the only external helper crate is `js-bridge`, no napi dependency).
pub mod js;
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;

/// Crate-root re-exports of the typed API (`port::*`).
pub use port::*;

#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;

