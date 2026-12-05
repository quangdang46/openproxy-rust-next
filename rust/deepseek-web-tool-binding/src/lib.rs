//! DeepSeek web tool-binding helpers — real-Rust port of the three
//! pure exports of `open-sse/translator/deepseekWebToolBinding.js`,
//! migrated off the rust-anything JS-semantics scaffold. Reference
//! behavior: the JS wrapper at
//! `js/9router/open-sse/translator/deepseekWebToolBinding.js`.
//!
//! Ported: [`as_record`], [`has_malformed_deep_seek_tool_markup`],
//! [`has_malformed_deep_seek_tool_intent`] (the last delegates to the
//! `webtools-rs` port of `./webTools.js` helpers, matching the JS
//! module which itself delegates to the same Rust crate).
//!
//! `validateToolArguments` stays JS-side (`js_only`: Ajv JSON-Schema
//! compilation behind a `WeakMap` cache — no Rust equivalent);
//! `finalizeBoundCalls`/`finalizeParsedToolCalls` call it plus
//! `getToolNonce` (a `WeakMap`+`Math.random` nonce that stays JS-side
//! in `web-tools`).
//!
//! Semantics (mirroring the recorded JS original):
//! - [`as_record`] — object → the object itself, anything else →
//!   `null`.
//! - [`has_malformed_deep_seek_tool_markup`] — `true` iff `text` is a
//!   non-blank string matching the DSML/tool-tag regex pair.
//! - [`has_malformed_deep_seek_tool_intent`] — markup check first,
//!   then loose-JSON parse + `arguments` key + emitted `name`/
//!   `command` resolving against `requestedTools`.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (113 cases) through the typed
//! API; `tests/unit.rs` covers the domain rules.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`Value` at the boundary** (plan §2.3): `text`/`value`/
//!   `requestedTools` are arbitrary JS values in the original; the
//!   plain-JSON domain cannot express wire markers (`$undefined`,
//!   `$utf16`, `$num`, …). Recorded cases containing markers are
//!   skipped and counted.
//! - **`requested_tools` stays `&Value`** — it is an arbitrary tool
//!   list shape consumed by `webtools-rs` helpers.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust (`serde_json`, `regex`,
//! `webtools-rs`) and graduated to the implementation — the typed API
//! delegates to `port::` directly. `src/wire.rs` + `src/napi.rs` are
//! the rust-anything N-API/binary-wire transition glue, compiled only
//! under the non-default `napi-compat` feature so `index.cjs` /
//! `open-sse/translator/deepseekWebToolBinding.js` keep working during
//! the JS→Rust transition. They are slated for deletion — see the
//! feature comment in `Cargo.toml`.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `asRecord(value)` → `Some(&value)` when `value` is a JSON object,
/// `None` for JS `null` otherwise.
///
/// Port of `asRecord` (`open-sse/translator/deepseekWebToolBinding.js:17`).
/// JS returns the *same* object reference; `Option<&Value>` preserves
/// that identity. Mirrors `port::as_record` (`Object → value`, else
/// `Null`).
pub fn as_record(value: &Value) -> Option<&Value> {
    matches!(value, Value::Object(_)).then_some(value)
}

/// `hasMalformedDeepSeekToolMarkup(text)` → `true` iff `text` is a
/// non-blank string containing DSML/tool-call markup.
///
/// Port of `hasMalformedDeepSeekToolMarkup`
/// (`open-sse/translator/deepseekWebToolBinding.js:111`). Non-string
/// `text` yields `false`, exactly as in JS.
pub fn has_malformed_deep_seek_tool_markup(text: &Value) -> Result<bool, String> {
    match port::has_malformed_deep_seek_tool_markup(text.clone())? {
        Value::Bool(b) => Ok(b),
        other => Err(format!(
            "has_malformed_deep_seek_tool_markup: unexpected result {other}"
        )),
    }
}

/// `hasMalformedDeepSeekToolIntent(text, requestedTools)` → `true`
/// only for output shapes that express tool intent but failed safe
/// parsing.
///
/// Port of `hasMalformedDeepSeekToolIntent`
/// (`open-sse/translator/deepseekWebToolBinding.js:116`). `text` is an
/// arbitrary JS value (non-strings yield `false` after the markup
/// check); `requestedTools` is forwarded verbatim to the `webtools-rs`
/// requested-tool-name helpers.
pub fn has_malformed_deep_seek_tool_intent(
    text: &Value,
    requested_tools: &Value,
) -> Result<bool, String> {
    match port::has_malformed_deep_seek_tool_intent(text.clone(), requested_tools.clone())? {
        Value::Bool(b) => Ok(b),
        other => Err(format!(
            "has_malformed_deep_seek_tool_intent: unexpected result {other}"
        )),
    }
}
