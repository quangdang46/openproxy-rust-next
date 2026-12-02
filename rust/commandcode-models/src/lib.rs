//! Command Code model-catalog parsing — `parseCommandCodeModels`.
//!
//! Real-Rust port of the one ported export of 9router
//! `open-sse/services/commandcodeModels.js`, migrated off the
//! rust-anything JS-semantics scaffold. Reference behavior: the JS
//! wrapper at `js/9router/open-sse/services/commandcodeModels.js`.
//!
//! Semantics, mirroring the recorded JS original:
//! - `data?.data` is used only when it is an array; anything else yields
//!   an empty catalog.
//! - A row is kept only when `model?.id` is truthy and `model.hidden` is
//!   falsy (JS truthiness on plain JSON).
//! - `name` is the first truthy of `model.display?.label`, `model.name`,
//!   `model.id` — `id` is truthy, so the chain always terminates.
//! - `description` is `model.display?.description || null`.
//! - `contextLength` echoes `model.context_length` verbatim (`None` when
//!   absent — JS `undefined`); `maxOutputTokens` echoes
//!   `model.maxOutputTokens ?? undefined` (`None` for absent **or**
//!   `null`).
//! - `isVL` is `inputModalities.includes("image")` (SameValueZero — only
//!   the string `"image"` matches); non-array `inputModalities` counts as
//!   `[]`.
//! - `isReasoning` is `reasoningEfforts.length > 0` — any non-empty
//!   array, element values irrelevant; non-array counts as `[]`.
//!
//! Field values are `serde_json::Value` because the vendor catalog is a
//! genuine arbitrary-JSON boundary: `id`/`name`/`description`/
//! `contextLength`/`maxOutputTokens` are echoed verbatim, exactly like
//! the JS original.
//!
//! The fetch half (`resolveCommandCodeModels`, `COMMANDCODE_MODELS_URL`)
//! stays JS-only — it needs `fetch` + the provider registry.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (1 223 cases) through
//! [`parse_command_code_models`].
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Wire-marker objects** (`{"$undefined":…}`, `{"$num":…}`,
//!   `{"$utf16":…}`, …) are a rust-anything wire-encoding artifact, not
//!   JSON. The typed API treats them as ordinary objects (so a marker
//!   `id` reads as truthy where JS `undefined` would filter the row).
//!   Real JSON payloads never contain them; `tests/recorded.rs` skips
//!   marker-bearing cases and counts them.
//! - **`undefined` vs absent.** JS emits own-properties whose value is
//!   `undefined` (`contextLength`, `maxOutputTokens`); JSON has no
//!   `undefined`, so [`CommandCodeModel::to_value`] omits `None` fields —
//!   identical to what `JSON.stringify` produces for the JS original.
//! - **Property reads on non-objects.** `model?.id`/`model.hidden`/
//!   `model.display?.*` on primitives yield `undefined` in JS; the typed
//!   accessor returns `None` for non-objects — same outcome.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` / `js/9router/open-sse/services/commandcodeModels.js`
//! keep working during the JS→Rust transition. The scaffold is slated for
//! deletion — see the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free and uses no JS-semantics helpers.
// The `napi-compat` transition module (src/napi.rs) retains the
// scaffold's `unsafe` buffer access, so the crate cannot carry
// `#![forbid(unsafe_code)]` until that feature is deleted.

use serde_json::{Map, Value, json};

/// One parsed Command Code catalog row — the `{id, name, description,
/// contextLength, maxOutputTokens, isVL, isReasoning}` object the JS
/// original builds per kept model.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandCodeModel {
    /// `model.id` verbatim (kept rows always have a truthy `id`).
    pub id: Value,
    /// First truthy of `display.label`, `name`, `id`.
    pub name: Value,
    /// `display.description || null` — `Value::Null` when absent/falsy.
    pub description: Value,
    /// `model.context_length` verbatim; `None` = JS `undefined`
    /// (property absent or explicitly `undefined`).
    pub context_length: Option<Value>,
    /// `model.maxOutputTokens ?? undefined`; `None` = absent or `null`.
    pub max_output_tokens: Option<Value>,
    /// `inputModalities.includes("image")`.
    pub is_vl: bool,
    /// `reasoningEfforts.length > 0`.
    pub is_reasoning: bool,
}

impl CommandCodeModel {
    /// The JS-shaped object: `contextLength`/`maxOutputTokens` keys are
    /// omitted when `None`, matching `JSON.stringify` of the original's
    /// `undefined`-valued properties.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("id".into(), self.id.clone());
        m.insert("name".into(), self.name.clone());
        m.insert("description".into(), self.description.clone());
        if let Some(v) = &self.context_length {
            m.insert("contextLength".into(), v.clone());
        }
        if let Some(v) = &self.max_output_tokens {
            m.insert("maxOutputTokens".into(), v.clone());
        }
        m.insert("isVL".into(), Value::Bool(self.is_vl));
        m.insert("isReasoning".into(), Value::Bool(self.is_reasoning));
        Value::Object(m)
    }
}

/// JS truthiness on plain JSON (`null`/`false`/`0`/`""` falsy; arrays and
/// objects always truthy).
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `obj.key` / `obj?.key` — objects only; primitives and arrays miss like
/// JS boxed property reads (`"x".id` → `undefined`).
fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

/// `model.display?.key` — two-level optional read.
fn display_prop<'a>(model: &'a Value, key: &str) -> Option<&'a Value> {
    prop(prop(model, "display").unwrap_or(&Value::Null), key)
}

/// `Array.isArray(x) ? x : []`.
fn array_or_empty<'a>(v: Option<&'a Value>) -> &'a [Value] {
    match v {
        Some(Value::Array(a)) => a,
        _ => &[],
    }
}

/// Parse a Command Code `/provider/v1/models?view=client` payload.
///
/// Port of `parseCommandCodeModels`
/// (`open-sse/services/commandcodeModels.js`). `data` is the decoded
/// response body; only its `data` array member is read.
pub fn parse_command_code_models(data: &Value) -> Vec<CommandCodeModel> {
    let items = array_or_empty(prop(data, "data"));
    let mut out = Vec::new();
    for model in items {
        // `.filter((model) => model?.id && !model.hidden)`
        let id = prop(model, "id").filter(|v| js_truthy(v));
        let Some(id) = id else { continue };
        if prop(model, "hidden").is_some_and(js_truthy) {
            continue;
        }

        let modalities = array_or_empty(prop(model, "inputModalities"));
        let efforts = array_or_empty(prop(model, "reasoningEfforts"));

        // `model.display?.label || model.name || model.id`
        let name = [display_prop(model, "label"), prop(model, "name"), Some(id)]
            .into_iter()
            .flatten()
            .find(|v| js_truthy(v))
            .cloned()
            .expect("id is truthy — chain always terminates");

        // `model.display?.description || null`
        let description = display_prop(model, "description")
            .filter(|v| js_truthy(v))
            .cloned()
            .unwrap_or(Value::Null);

        // `model.context_length` — verbatim, absent → undefined → None.
        let context_length = prop(model, "context_length").cloned();

        // `model.maxOutputTokens ?? undefined` — nullish → None.
        let max_output_tokens = prop(model, "maxOutputTokens")
            .filter(|v| !v.is_null())
            .cloned();

        // `modalities.includes("image")` — SameValueZero.
        let is_vl = modalities.iter().any(|m| *m == json!("image"));

        out.push(CommandCodeModel {
            id: id.clone(),
            name,
            description,
            context_length,
            max_output_tokens,
            is_vl,
            is_reasoning: !efforts.is_empty(),
        });
    }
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
