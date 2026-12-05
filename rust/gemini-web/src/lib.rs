//! Gemini-web image prompt builder — `buildImagePrompt`.
//!
//! Real-Rust port of `open-sse/executors/gemini-web/imageGen.js:87`,
//! migrated off the rust-anything JS-semantics scaffold. Everything
//! else in the executor (capabilities wrappers, mode selection,
//! browser/DOM/image-gen plumbing) stays JS-side — see `port.rs`'s
//! `js_only` notes.
//!
//! Semantics (`imageGen.js:87`):
//! ```js
//! const hints = size ? ` (aspect ratio ${size})` : "";
//! return `Generate an image${hints}: ${prompt}`;
//! ```
//! Both operands go through JS `ToString` inside a template literal;
//! `size` is gated by JS truthiness (so `""`, `0`, `false`, `null`,
//! `undefined` omit the hint while `[]` and `{}` include it).
//!
//! API boundary: `prompt`/`size` are `&serde_json::Value` — the parsed
//! JS arguments. Plain JSON only; wire markers and exotic JS values
//! (functions, symbols, bigint, Dates, class instances) are
//! unrepresentable — see divergences.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (88 cases) through the typed API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`String(number)` formatting.** JS `Number.prototype.toString`
//!   uses exponent notation outside [1e-6, 1e21); the typed API
//!   approximates with Rust's shortest-round-trip `Display`. The
//!   recorded corpus only exercises `0` and integer array elements —
//!   identical results there.
//! - **Wire markers** (`$undefined`, `$utf16`, `$num`, …) are plain
//!   objects to the typed API: `{"$undefined":true}` stringifies as
//!   `"[object Object]"` and is truthy, where JS sees `undefined`
//!   (falsy, `"undefined"`). Callers must pass real JSON.
//! - **Lone surrogates / UTF-16 edge cases** cannot exist in `&str`.
//! - **Objects with custom `toString`** stringify as
//!   `"[object Object]"` — matching plain JSON objects in JS.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. Slated for deletion — see `Cargo.toml`.

use serde_json::Value;

/// Approximation of JS `String(number)` — see divergences.
fn js_number_to_string(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n.is_infinite() {
        return if n > 0.0 {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        };
    }
    if n == n.trunc() && n.abs() < 1e21 {
        format!("{n:.0}")
    } else {
        format!("{n}")
    }
}

/// JS truthiness over plain JSON (no wire markers).
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// JS `String(v)` / template-literal `${v}` for the JSON-representable
/// subset. In JS `undefined`/`null` array elements join as `""`, but
/// top-level `null` stringifies as `"null"`.
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if x.is_null() {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// Port of `buildImagePrompt` (`open-sse/executors/gemini-web/imageGen.js:87`).
///
/// `size` truthy → `" (aspect ratio {size})"` hint is inserted between
/// `"Generate an image"` and `": {prompt}"`.
pub fn build_image_prompt(prompt: &Value, size: &Value) -> String {
    let mut out = String::from("Generate an image");
    if js_truthy(size) {
        out.push_str(" (aspect ratio ");
        out.push_str(&js_to_string(size));
        out.push(')');
    }
    out.push_str(": ");
    out.push_str(&js_to_string(prompt));
    out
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
