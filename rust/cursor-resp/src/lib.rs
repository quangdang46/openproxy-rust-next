//! Cursor → OpenAI response passthrough — `cursor_to_openai_response`.
//!
//! Real-Rust port of 9router
//! `open-sse/translator/response/cursor-to-openai.js`
//! (`cursorToOpenAIResponse`), migrated off the rust-anything JS-semantics
//! scaffold. Reference behavior: the JS wrapper at
//! `js/9router/open-sse/translator/response/cursor-to-openai.js`.
//!
//! Semantics: `CursorExecutor` already emits OpenAI-format chunks, so the
//! translator is a passthrough — every truthy `chunk` is returned
//! unchanged; only a falsy `chunk` maps to `null`. The `object === ... &&
//! choices` shape checks in the original only document the expected
//! shapes; no branch filters. The `state` parameter is accepted for
//! signature parity and unused, exactly as in the JS original — the typed
//! API drops it.
//!
//! `serde_json::Value` is kept in the signature deliberately: this
//! translator's whole job is identity on an arbitrary JSON chunk (plan
//! §2.3/§7 — passthrough translators may keep `Value` but drop the
//! JS-semantics engine, which this crate does in the default build).
//!
//! Truthiness is evaluated over **plain JSON** only: `null`, `false`,
//! `0`/`-0`, `""` are falsy; arrays and objects (including empty ones)
//! are truthy. JS marker objects (`{"$undefined":true}`, `{"$num":"0"}`,
//! `{"$bigint":"0"}`, `{"$utf16":[]}`) are a wire-encoding artifact of the
//! `napi-compat` bridge — inside the real API they are ordinary objects
//! and therefore truthy (see divergences below).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (272 cases) through
//! [`cursor_to_openai_response`].
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Marker objects.** Falsy JS values that only exist as wire markers
//!   (`undefined`, `NaN`, `-0`, `0n`, lone-surrogate/empty strings) cannot
//!   be expressed as plain `Value`; as literal objects they are truthy.
//!   Real callers pass decoded chunks, never markers.
//! - **`state` dropped.** Unused in the original; the typed API has one
//!   parameter.
//! - **Return type.** `Option<&Value>`: `Some(chunk)` ≡ JS truthy
//!   passthrough, `None` ≡ JS `null`.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` / the JS wrapper keep working during the
//! JS→Rust transition. Wire-unencodable arguments still delegate to the
//! preserved `.cursor-to-openai.orig.js` oracle on the JS side. The
//! scaffold is slated for deletion — see the feature comment in
//! `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition module
// (src/napi.rs) retains the scaffold's `unsafe` buffer access, so the crate
// cannot carry `#![forbid(unsafe_code)]` until that feature is deleted.

use serde_json::Value;

/// JS truthiness over plain JSON values (no marker decoding — see crate
/// docs). `NaN` cannot occur in `serde_json::Value`, so the check reduces
/// to `!= 0.0` for numbers (`-0.0 == 0.0`).
fn json_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// Cursor-to-OpenAI response translation — a truthiness passthrough.
///
/// Port of `cursorToOpenAIResponse`
/// (`open-sse/translator/response/cursor-to-openai.js`). Returns `Some`
/// with the chunk itself when it is truthy, `None` when falsy (JS `null`).
/// `state` is unused in the original and absent here.
pub fn cursor_to_openai_response(chunk: &Value) -> Option<&Value> {
    if json_truthy(chunk) {
        Some(chunk)
    } else {
        None
    }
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
