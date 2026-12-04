//! RTK ("Rust Token Killer") log formatters — real-Rust port of the
//! pure exports of 9router `open-sse/rtk/`, migrated off the
//! rust-anything JS-semantics scaffold. Reference behavior: the JS
//! originals at `js/9router/open-sse/rtk/` (`index.js`,
//! `headroom.js`, `pxpipe.js`).
//!
//! Ported (the five pure, synchronous exports):
//! - [`format_rtk_log`] — `formatRtkLog(stats)` → `Option<String>`
//!   (`None` ≡ JS `null`).
//! - [`format_headroom_log`] — `formatHeadroomLog(stats)`.
//! - [`format_headroom_size_log`] — `formatHeadroomSizeLog(diagnostics)`
//!   (returns `""` — `Some("")`, not `None` — when snapshots are absent).
//! - [`is_headroom_phantom_savings`] — `isHeadroomPhantomSavings(stats,
//!   diagnostics, minShrinkRatio = 0.05)`.
//! - [`format_pxpipe_log`] — `formatPxpipeLog(summary)`.
//!
//! Arguments stay `serde_json::Value`: the JS originals read arbitrary
//! properties off plain objects and apply JS `||`, `>`, template-literal
//! `String()` coercion and `Number.prototype.toFixed` — all reproduced
//! by `port::` (which graduated to the implementation; see below).
//!
//! Stays JS-side (`js_only` in rust-anything.json — not in this API):
//! `safeApply`, `injectCaveman`, `compressMessages`,
//! `injectPonytail`, `injectSystemPrompt`, `autoDetectFilter`,
//! `injectCustomPrompt`, `compressWithHeadroom`, `compressWithPxpipe`,
//! `resolveFilter`, `allFilters` — they take/return JS function values,
//! mutate bodies in place, or do fetch/timer IO.
//!
//! Recorded-case verification: this crate has **no `cases.jsonl`** —
//! `rust-anything record` was never run for the root `open-sse/rtk/`
//! unit (the sibling crates `rtk-autodetect`, `rtk-filters` and
//! `rtk-system-inject` have corpora; this one does not). `tests/unit.rs`
//! covers the documented semantics by hand; a `record` pass is still
//! owed before this crate can claim diff-verified parity.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Wire-marker objects** (`{"$undefined":…}`, `{"$num":…}`,
//!   `{"$utf16":…}`, `{"$bytes":…}`, `{"$map":…}`, `{"$set":…}`,
//!   `{"$function":…}`) are a rust-anything transport artifact the
//!   typed API treats as ordinary marker-aware values via
//!   `js`/`port` helpers; plain-JSON callers never produce them.
//! - **`min_shrink_ratio`** is `Option<&Value>`: `None` models JS
//!   `undefined` (the `= 0.05` default applies); `Some(Value::Null)`
//!   models JS `null` → `Number(null)` → `0`, matching the original.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust (`serde`/`serde_json` only —
//! no N-API) and graduated to the implementation: the typed API below
//! delegates to `port::` directly, so they stay compiled unconditionally
//! for rlib consumers. `src/wire.rs` + `src/napi.rs` are the
//! rust-anything N-API/binary-wire transition glue, compiled only under
//! the non-default `napi-compat` feature so `index.cjs` keeps working
//! during the JS→Rust transition. They are slated for deletion — see
//! the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition
// module (src/napi.rs + src/wire.rs) retains the scaffold's `unsafe`
// buffer access, so the crate cannot carry `#![forbid(unsafe_code)]`
// until that feature is deleted.

pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;

use serde_json::Value;

/// `port::` returns `Value::String` or `Value::Null` for the log
/// formatters; collapse that to the typed `Option<String>` (`None` ≡
/// JS `null`).
fn string_or_null(v: Value, fname: &str) -> Result<Option<String>, String> {
    match v {
        Value::String(s) => Ok(Some(s)),
        Value::Null => Ok(None),
        other => Err(format!(
            "rtk: {fname} returned a non-string/non-null value: {other}"
        )),
    }
}

/// `formatRtkLog(stats)` → the `[RTK] saved …` log line, or `None`
/// (JS `null`) when there is nothing to report.
///
/// Port of `formatRtkLog` (`open-sse/rtk/index.js:149`).
pub fn format_rtk_log(stats: &Value) -> Result<Option<String>, String> {
    string_or_null(port::format_rtk_log(stats.clone())?, "formatRtkLog")
}

/// `formatHeadroomLog(stats)` → the `reported token delta=…` log line,
/// or `None` (JS `null`) when `stats` is falsy.
///
/// Port of `formatHeadroomLog` (`open-sse/rtk/headroom.js:526`).
pub fn format_headroom_log(stats: &Value) -> Result<Option<String>, String> {
    string_or_null(
        port::format_headroom_log(stats.clone())?,
        "formatHeadroomLog",
    )
}

/// `formatHeadroomSizeLog(diagnostics)` → the `body=…B→…B …` size
/// diagnostics line. Returns `Some("")` (JS `""`, not `null`) when the
/// before/after snapshots are missing or falsy.
///
/// Port of `formatHeadroomSizeLog` (`open-sse/rtk/headroom.js:535`).
pub fn format_headroom_size_log(diagnostics: &Value) -> Result<Option<String>, String> {
    string_or_null(
        port::format_headroom_size_log(diagnostics.clone())?,
        "formatHeadroomSizeLog",
    )
}

/// `isHeadroomPhantomSavings(stats, diagnostics, minShrinkRatio)` →
/// whether reported token savings came with no real byte shrink.
///
/// `min_shrink_ratio`: `None` ≡ JS `undefined` (default `0.05` applies);
/// `Some(v)` is the raw JS value (`null` → `Number(null)` → `0`).
///
/// Port of `isHeadroomPhantomSavings` (`open-sse/rtk/headroom.js:545`).
pub fn is_headroom_phantom_savings(
    stats: &Value,
    diagnostics: &Value,
    min_shrink_ratio: Option<&Value>,
) -> Result<bool, String> {
    let msr = min_shrink_ratio
        .cloned()
        .unwrap_or_else(crate::js::undefined);
    match port::is_headroom_phantom_savings(stats.clone(), diagnostics.clone(), msr)? {
        Value::Bool(b) => Ok(b),
        other => Err(format!(
            "rtk: isHeadroomPhantomSavings returned a non-boolean value: {other}"
        )),
    }
}

/// `formatPxpipeLog(summary)` → the `imaged …ch → …` log line, or `None`
/// (JS `null`) when the summary is absent or `applied` is falsy.
///
/// Port of `formatPxpipeLog` (`open-sse/rtk/pxpipe.js:100`).
pub fn format_pxpipe_log(summary: &Value) -> Result<Option<String>, String> {
    string_or_null(port::format_pxpipe_log(summary.clone())?, "formatPxpipeLog")
}
