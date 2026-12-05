//! Pure synchronous helpers from 9router `open-sse/services/combo.js`,
//! migrated off the rust-anything JS-semantics scaffold to a typed Rust
//! API. Stateful/async exports (`reorderByCapabilities`,
//! `getRotatedModels`/`resetComboRotation`/`normalizeStickyLimit`/
//! `rotateModelsFromIndex`, `peekComboResponse`/`handleComboChat`/
//! `handleFusionChat`) stay JS-side — see `src/port.rs` header.
//!
//! Exports (JS names in parentheses):
//! - [`detect_required_capabilities`] — `detectRequiredCapabilities(body)`
//!   → ordered `Vec<String>` of required capabilities (`"vision"`,
//!   `"pdf"`, `"audioInput"`, `"videoInput"`). JS returned a `Set`; the
//!   port already dedupes in insertion order, so `Vec` preserves it.
//! - [`is_zero_content_response`] — `isZeroContentResponse(data)` →
//!   `bool` (OpenAI `choices` / Anthropic `content` shapes).
//! - [`get_combo_models_from_data`] — `getComboModelsFromData(modelStr,
//!   combosData)` → `Option<Value>`: the matched combo's `models` value,
//!   `None` where JS returned `null` (no match / empty models).
//!
//! ## Value-domain contract
//!
//! Arguments and the `models` result are `serde_json::Value` because the
//! JS inputs are open-shaped request/response bodies. The engine
//! (`src/port.rs`, built on `js-bridge`) still interprets rust-anything
//! wire-marker objects (`{"$undefined":…}`, `{"$utf16":…}`, `{"$num":…}`,
//! `{"$set":…}`, …) as the JS values they encode — that is how the
//! recorded corpus replays byte-for-byte. Plain-JSON callers simply never
//! produce markers. Transport markers never leak into typed returns:
//! `$set` is unwrapped to `Vec<String>`, booleans to `bool`, and `null`
//! to `None`.
//!
//! ## Transition artifacts
//!
//! `src/napi.rs` (behind the non-default `napi-compat` feature) keeps
//! the scaffold's `#[napi]` JSON-string surface for `index.cjs` during
//! the JS→Rust transition. `src/{js,port}.rs` are the shared
//! JS-semantics engine, compiled always — they are the port, not
//! scaffold. See the feature comment in `Cargo.toml`.

use serde_json::Value;

mod js;
mod port;

#[cfg(feature = "napi-compat")]
mod napi;

/// `detectRequiredCapabilities(body)` → JS `Set` unwrapped to an
/// insertion-ordered `Vec<String>`.
pub fn detect_required_capabilities(body: &Value) -> Result<Vec<String>, String> {
    let out = port::detect_required_capabilities(body.clone())?;
    // port always returns `{"$set": [...]}` on success.
    let items = out
        .get("$set")
        .and_then(Value::as_array)
        .ok_or_else(|| "internal: detectRequiredCapabilities did not return a $set".to_string())?;
    items
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_string)
                .ok_or_else(|| "internal: non-string capability in $set".to_string())
        })
        .collect()
}

/// `isZeroContentResponse(data)` → `bool`.
pub fn is_zero_content_response(data: &Value) -> Result<bool, String> {
    let out = port::is_zero_content_response(data.clone())?;
    out.as_bool()
        .ok_or_else(|| "internal: isZeroContentResponse did not return a boolean".to_string())
}

/// `getComboModelsFromData(modelStr, combosData)` → the matched combo's
/// `models` value, or `None` where JS returned `null`.
pub fn get_combo_models_from_data(
    model_str: &Value,
    combos_data: &Value,
) -> Result<Option<Value>, String> {
    let out = port::get_combo_models_from_data(model_str.clone(), combos_data.clone())?;
    Ok(if out.is_null() { None } else { Some(out) })
}
