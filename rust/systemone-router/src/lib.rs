//! SystemOne router helpers — the pure synchronous exports of
//! `open-sse/services/systemoneRouter.js`.
//!
//! Real-Rust port migrated off the rust-anything JS-semantics
//! scaffold. Four functions:
//!
//! - [`extract_prompt_state`] — latest user-ish message text (or
//!   `body.prompt`/`body.input` string), trimmed and sliced to
//!   `max_chars` UTF-16 units (default 2000).
//! - [`build_choice_criteria`] — `{model: null}` object of unique
//!   trimmed model names (first-seen order is irrelevant — JS own-key
//!   ordering puts canonical array indices first, but these keys are
//!   never canonical indices unless a model name is numeric).
//! - [`parse_system_one_route_answer`] — `{choice, confidence,
//!   probabilities}` extracted from a SystemOne route-answer JSON.
//! - [`order_models_by_choice`] — stable reorder putting the chosen
//!   model first and sorting the rest by `probabilities` descending
//!   (JS `sort` via `js-bridge`'s V8-TimSort port for <64 elements).
//!
//! The sticky-session store fns (`getStickyComboModel`,
//! `setStickyComboModel`, `clearStickyComboSession`,
//! `pruneStickyComboSessions`, `resetStickyComboStore`) stay JS-side —
//! they mutate a `Map` keyed store with `Date.now()` TTLs.
//!
//! All four take and return `serde_json::Value` because the domain is
//! dynamic JSON; wire-marker objects (`$undefined`, `$utf16`, `$num`,
//! `$bigint`, `$date`, `$map`, `$set`, `$bytes`, `$buffer`,
//! `$aliasproto`, and this crate's `$utf16obj` side-channel for
//! lone-surrogate object keys) are honored exactly as the JS
//! semantics require — see `src/port.rs`.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (217 cases);
//! `tests/unit.rs` covers each function.
//!
//! Documented divergences from the JS original
//! (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`max_chars` is `Option<&Value>`.** JS `maxChars = 2000`
//!   defaults only on `undefined`; `None` maps to that default. Any
//!   other value passes through verbatim and is coerced by the port
//!   exactly like JS (`ToIntegerOrInfinity`, negative-from-end slice
//!   semantics, BigInt → TypeError).
//! - **`$date` → number/string coercions** use the ISO-8601 subset
//!   `Date#toISOString()` emits; `String($date)` approximates
//!   `Date.prototype.toString` as `"Invalid Date"` (locale/TZ
//!   dependent — documented UNKNOWN).
//! - **Errors are `String`s** carrying the JS `"TypeError: …"`
//!   message.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust (`serde_json` + `js-bridge`)
//! and graduated to the implementation. `src/napi.rs` is the
//! rust-anything N-API transition glue, compiled only under the
//! non-default `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/services/systemoneRouter.js` keep working
//! during the JS→Rust transition. It is slated for deletion — see the
//! feature comment in `Cargo.toml`.

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
mod napi;

/// `extractPromptState(body, maxChars = 2000)`.
///
/// Returns the extracted text as a `Value` (plain string, or a
/// `$utf16` marker for lone-surrogate results). `max_chars` is `None`
/// for the JS default.
pub fn extract_prompt_state(
    body: &Value,
    max_chars: Option<&Value>,
) -> Result<Value, String> {
    let max_chars = max_chars.cloned().unwrap_or_else(js::undefined);
    port::extract_prompt_state(body.clone(), max_chars)
}

/// `buildChoiceCriteria(models)` — `{"model": null}` map of unique
/// trimmed model names; non-array input yields `{}`.
pub fn build_choice_criteria(models: &Value) -> Result<Value, String> {
    port::build_choice_criteria(models.clone())
}

/// `parseSystemOneRouteAnswer(json)` — `{choice, confidence,
/// probabilities}` or `null`.
pub fn parse_system_one_route_answer(json: &Value) -> Result<Value, String> {
    port::parse_system_one_route_answer(json.clone())
}

/// `orderModelsByChoice(models, choiceResult)` — reordered array (or
/// the input unchanged when the choice is absent/not a member).
pub fn order_models_by_choice(
    models: &Value,
    choice_result: &Value,
) -> Result<Value, String> {
    port::order_models_by_choice(models.clone(), choice_result.clone())
}
