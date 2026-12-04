//! Model catalog builder — `build(catalog, entries)`.
//!
//! Real-Rust port of 9router `src/lib/modelCatalog/sync.js` (`build`),
//! migrated off the rust-anything JS-semantics scaffold. Reference
//! behavior: `js/9router/src/lib/modelCatalog/sync.js` (the JS wrapper
//! delegates `build` here via `rust/model-catalog/index.cjs`).
//!
//! What `build` computes, in order:
//! 1. **`models`** — for every provider in the upstream `catalog` JSON,
//!    each model id is reduced to its base id (`"vendor/GLM-4.6V:free"`
//!    → `"glm-4.6v"`) and, when its `modalities.input` declares
//!    image/pdf/audio/video inputs, emits `"<local>:<baseId>"` →
//!    modality flags (`vision`/`pdf`/`audioInput`/`videoInput`) for
//!    every local provider key that resolves to that upstream provider
//!    (plus the upstream id itself when it is not shadowed).
//! 2. **`providers`** — for every registered `entries` pair, resolves
//!    the local provider to its upstream catalog provider (direct key
//!    match, else the provider-alias table), looks up the catalog
//!    model's `limit.context`/`limit.output`, and records a delta vs
//!    the `current` capabilities snapshot when the upstream value is
//!    positive, not contradicted by `contextLength` (context only),
//!    and differs by more than [`LIMIT_TOLERANCE`] (10%).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (88 cases) through
//! [`CatalogEntry::from_value`] + [`build_catalog`]; `tests/unit.rs`
//! covers the domain semantics.
//!
//! Documented divergences from the JS original (`INTENTIONAL_CHANGE`
//! candidates — see docs/migration/real-crate-migration.md):
//! - **`entries` is `&[CatalogEntry]`.** JS iterates `entries` with
//!   `for...of` (arrays AND strings; anything else throws
//!   `"value is not iterable"`), destructures each element (null →
//!   TypeError), and coerces `provider`/`model`/`contextLength`/`current`
//!   with full JS property-key/`ToNumber` semantics. The typed API
//!   requires an array of [`CatalogEntry`]s; [`CatalogEntry::from_value`]
//!   reproduces the destructure for plain JSON (`null` → `Err`).
//!   String-iterable and non-iterable `entries` arguments, wire-marker
//!   objects (`$undefined`/`$num`/…), and JS `TypeError`s for
//!   non-iterables are unrepresentable.
//! - **`catalog` stays `&Value`.** The upstream catalog is a genuinely
//!   arbitrary remote JSON document, so the typed boundary keeps
//!   `serde_json::Value` — but only plain-JSON semantics (no wire
//!   markers). `object_entries` quirks are preserved: canonical
//!   integer keys sort first, arrays iterate by index, strings by
//!   char, `null` → `Err("Cannot convert undefined or null to object")`,
//!   other primitives yield no entries.
//! - **`current` TypeErrors are preserved.** JS reads
//!   `current.contextWindow`/`current.maxOutput` lazily on the delta
//!   path; `undefined`/`null` `current` throws there. [`CatalogEntry`]
//!   keeps `current: Option<Value>` — `None` reproduces the
//!   `undefined` TypeError and `Some(Value::Null)` the `null` one, but
//!   only when the delta path actually reads the field.
//! - **`contextLength` is `Option<Value>`** with JS truthiness
//!   (`0`/`""`/`null`/`false`/absent → "no declared length").
//! - **Number formatting** in `prop_key` uses V8-exact
//!   `js_bridge::js::number_to_string`.
//! - **`modalities.input`** iterates arrays/strings like JS
//!   `for...of`; a truthy non-iterable (e.g. a number) reproduces
//!   `Err("value is not iterable")`. Only exact `"image"`/`"pdf"`/
//!   `"audio"`/`"video"` strings declare modalities.
//!
//! ## Transition artifacts
//!
//! `src/{js,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/src/lib/modelCatalog/sync.js` keep working during the
//! JS→Rust transition. The scaffold is slated for deletion — see the
//! feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition
// module (src/napi.rs) retains the scaffold's `unsafe` buffer access,
// so the crate cannot carry `#![forbid(unsafe_code)]` until that
// feature is deleted.

use serde_json::{Map, Value};
use std::collections::HashMap;

/// Relative tolerance for the context/output delta check —
/// `Math.abs(a - b) / b > 0.1`.
pub const LIMIT_TOLERANCE: f64 = 0.1;

/// A declared input modality — the `modalities.input` entries that map
/// to capability flags, in first-seen (JS object-key) order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputModality {
    /// `"image"` → `vision` flag.
    Vision,
    /// `"pdf"` → `pdf` flag.
    Pdf,
    /// `"audio"` → `audioInput` flag.
    AudioInput,
    /// `"video"` → `videoInput` flag.
    VideoInput,
}

impl InputModality {
    /// The JS capability-flag key this modality sets.
    pub fn flag_key(self) -> &'static str {
        match self {
            Self::Vision => "vision",
            Self::Pdf => "pdf",
            Self::AudioInput => "audioInput",
            Self::VideoInput => "videoInput",
        }
    }

    fn from_input(s: &str) -> Option<Self> {
        Some(match s {
            "image" => Self::Vision,
            "pdf" => Self::Pdf,
            "audio" => Self::AudioInput,
            "video" => Self::VideoInput,
            _ => return None,
        })
    }
}

/// The `providers[provider][model]` delta record — which catalog
/// `limit` fields exceed the `current` capabilities snapshot. Absent
/// fields mean "no delta" (JS only assigns keys it inserted).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderDelta {
    /// `limit.context` verbatim, when it beats `current.contextWindow`
    /// beyond [`LIMIT_TOLERANCE`].
    pub context_window: Option<Value>,
    /// `limit.output` verbatim, when it beats `current.maxOutput`
    /// beyond [`LIMIT_TOLERANCE`].
    pub max_output: Option<Value>,
}

impl ProviderDelta {
    fn is_empty(&self) -> bool {
        self.context_window.is_none() && self.max_output.is_none()
    }

    /// The JS delta object — keys in `contextWindow`, `maxOutput`
    /// insertion order, only when present.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        if let Some(v) = &self.context_window {
            m.insert("contextWindow".to_string(), v.clone());
        }
        if let Some(v) = &self.max_output {
            m.insert("maxOutput".to_string(), v.clone());
        }
        Value::Object(m)
    }
}

/// The `build` result — the `{models, providers}` pair written to the
/// catalog file. Both maps are insertion ordered with JS last-write-
/// wins key semantics (see [`ordered_insert`]).
#[derive(Debug, Clone, Default)]
pub struct ModelCatalog {
    /// `"<localProvider>:<baseModelId>"` → declared input modalities.
    pub models: Vec<(String, Vec<InputModality>)>,
    /// provider → model id → detected limit delta.
    pub providers: Vec<(String, Vec<(String, ProviderDelta)>)>,
}

impl ModelCatalog {
    /// Look up declared modalities for a `"provider:modelId"` key.
    pub fn modalities(&self, key: &str) -> Option<&[InputModality]> {
        self.models
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_slice())
    }

    /// Look up the provider delta for `(provider, model)`.
    pub fn delta(&self, provider: &str, model: &str) -> Option<&ProviderDelta> {
        self.providers
            .iter()
            .find(|(p, _)| p == provider)?
            .1
            .iter()
            .find(|(m, _)| m == model)
            .map(|(_, d)| d)
    }

    /// The `{models, providers}` JSON object — the shape the JS
    /// original returns and `sync.js` serializes.
    pub fn to_value(&self) -> Value {
        let mut models = Map::new();
        for (key, mods) in &self.models {
            let mut flags = Map::new();
            for m in mods {
                flags.insert(m.flag_key().to_string(), Value::Bool(true));
            }
            models.insert(key.clone(), Value::Object(flags));
        }
        let mut providers = Map::new();
        for (provider, entries) in &self.providers {
            let mut inner = Map::new();
            for (model, delta) in entries {
                inner.insert(model.clone(), delta.to_value());
            }
            providers.insert(provider.clone(), Value::Object(inner));
        }
        let mut out = Map::new();
        out.insert("models".to_string(), Value::Object(models));
        out.insert("providers".to_string(), Value::Object(providers));
        Value::Object(out)
    }
}

/// One registered provider/model pair — an `entries` element of
/// `build(catalog, entries)`.
#[derive(Debug, Clone, PartialEq)]
pub struct CatalogEntry {
    /// `entry.provider` — the local registry provider id.
    pub provider: String,
    /// `entry.model` — the registry model id. `None` models a missing
    /// or non-string `model` member (JS reaches
    /// `"modelId.includes is not a function"` only when the provider
    /// resolves to a catalog bucket).
    pub model: Option<String>,
    /// `entry.contextLength` — `None` models JS `undefined`/`null`;
    /// read with JS truthiness only.
    pub context_length: Option<Value>,
    /// `entry.current` — the capabilities snapshot
    /// (`{contextWindow, maxOutput, …}`). `None` models JS `undefined`:
    /// reading `.contextWindow`/`.maxOutput` off it reproduces the JS
    /// TypeError on the delta path; `Some(Value::Null)` reproduces the
    /// `null` TypeError.
    pub current: Option<Value>,
}

impl CatalogEntry {
    /// Extract an entry the way `const { provider, model,
    /// contextLength, current } = entry` does for plain JSON.
    ///
    /// `Err` reproduces the JS destructure TypeError for `null`
    /// (`"Cannot destructure property of null or undefined"`). Wire
    /// markers and non-object primitives are treated as ordinary
    /// values — see the crate docs for the divergences.
    pub fn from_value(v: &Value) -> Result<Self, String> {
        if v.is_null() {
            return Err("Cannot destructure property of null or undefined".into());
        }
        Ok(Self {
            provider: prop_key(v.get("provider")),
            model: v.get("model").and_then(Value::as_str).map(str::to_string),
            context_length: v.get("contextLength").cloned(),
            current: v.get("current").cloned(),
        })
    }
}

/// `"zai-org/GLM-4.6V:free"` → `"glm-4.6v"`.
fn base_id(model_id: &str) -> String {
    let without_vendor = model_id.rsplit('/').next().unwrap_or(model_id);
    without_vendor
        .to_lowercase()
        .split(':')
        .next()
        .unwrap_or("")
        .to_string()
}

fn provider_alias(provider: &str) -> Option<&'static str> {
    Some(match provider {
        "github" => "github-copilot",
        "glm" => "zai",
        "glm-cn" => "zhipuai",
        "claude" => "anthropic",
        "gemini" => "google",
        "kimi" => "moonshotai",
        "kimi-cn" => "moonshotai-cn",
        "qwen" => "alibaba",
        "qwen-cn" => "alibaba-cn",
        "zhipu" => "zhipuai",
        "hunyuan" => "tencent",
        "doubao" => "volcengine",
        "cloudflare-ai" => "cloudflare-workers-ai",
        _ => return None,
    })
}

/// JS-truthiness for plain JSON (`undefined` is `None`).
fn js_falsy(v: Option<&Value>) -> bool {
    match v {
        None => true,
        Some(Value::Null) => true,
        Some(Value::Bool(b)) => !*b,
        Some(Value::Number(n)) => n.as_f64() == Some(0.0),
        Some(Value::String(s)) => s.is_empty(),
        _ => false,
    }
}

/// JS `ToNumber` for the numeric fields we read (plain JSON only).
fn js_to_f64(v: Option<&Value>) -> Option<f64> {
    match v {
        Some(Value::Number(n)) => n.as_f64(),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                Some(0.0)
            } else {
                t.parse::<f64>().ok()
            }
        }
        Some(Value::Bool(b)) => Some(if *b { 1.0 } else { 0.0 }),
        Some(Value::Null) | None => Some(0.0),
        _ => None,
    }
}

fn js_gt_zero(v: Option<&Value>) -> bool {
    js_to_f64(v).map(|n| n > 0.0).unwrap_or(false)
}

/// `Math.abs(a - b) / b > LIMIT_TOLERANCE`, NaN-safe like JS.
fn exceeds_tolerance(delta_value: Option<&Value>, current: Option<&Value>) -> bool {
    let (Some(a), Some(b)) = (js_to_f64(delta_value), js_to_f64(current)) else {
        return false;
    };
    (a - b).abs() / b > LIMIT_TOLERANCE
}

/// Property-key coercion (`obj[key]`): strings stay, numbers/bools
/// stringify (V8-exact), `null` → `"null"`, missing → `"undefined"`.
fn prop_key(v: Option<&Value>) -> String {
    match v {
        None => "undefined".to_string(),
        Some(Value::Null) => "null".to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Object(_)) => "[object Object]".to_string(),
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                Value::Bool(b) => b.to_string(),
                Value::Number(n) => {
                    js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN))
                }
                Value::String(s) => s.clone(),
                _ => String::new(),
            })
            .collect::<Vec<_>>()
            .join(","),
    }
}

/// `Object.entries(v)`: objects and arrays by index, strings by code
/// unit, other primitives yield nothing; `null` throws.
fn object_entries(v: &Value) -> Result<Vec<(String, Value)>, String> {
    match v {
        Value::Object(m) => {
            // JS orders canonical integer keys numerically first.
            let mut int_keys: Vec<(u64, &String)> = Vec::new();
            let mut rest: Vec<&String> = Vec::new();
            for k in m.keys() {
                match canonical_index(k) {
                    Some(i) => int_keys.push((i, k)),
                    None => rest.push(k),
                }
            }
            int_keys.sort_by_key(|(i, _)| *i);
            Ok(int_keys
                .into_iter()
                .map(|(_, k)| (k.clone(), m[k].clone()))
                .chain(rest.into_iter().map(|k| (k.clone(), m[k].clone())))
                .collect())
        }
        Value::Array(a) => Ok(a
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v.clone()))
            .collect()),
        Value::String(s) => Ok(s
            .chars()
            .enumerate()
            .map(|(i, c)| (i.to_string(), Value::String(c.to_string())))
            .collect()),
        Value::Null => Err("Cannot convert undefined or null to object".into()),
        _ => Ok(Vec::new()),
    }
}

fn canonical_index(key: &str) -> Option<u64> {
    if key.is_empty() || (key.starts_with('0') && key.len() > 1) {
        return None;
    }
    if !key.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u64 = key.parse().ok()?;
    (n < u32::MAX as u64).then_some(n)
}

/// `for (const x of v)`: arrays and strings iterate; anything else
/// throws (reached only for truthy non-iterables — falsy input is
/// filtered by the caller like `|| []`).
fn js_iterate(v: &Value) -> Result<Vec<Value>, String> {
    match v {
        Value::Array(a) => Ok(a.clone()),
        Value::String(s) => Ok(s.chars().map(|c| Value::String(c.to_string())).collect()),
        _ => Err("value is not iterable".into()),
    }
}

/// `model?.modalities?.input || []` iterated with `for...of`, reduced
/// to the recognized [`InputModality`]s (first-seen order, deduped like
/// the JS `declared` object keys).
fn declared_modalities(v: Option<&Value>) -> Result<Vec<InputModality>, String> {
    let Some(v) = v else { return Ok(Vec::new()) };
    if js_falsy(Some(v)) {
        return Ok(Vec::new());
    }
    let mut out: Vec<InputModality> = Vec::new();
    for item in js_iterate(v)? {
        // JS coerces each item (`String(item)`-ish) before the lookup;
        // only string items can ever match the modality names.
        let s = match &item {
            Value::String(s) => s.as_str(),
            Value::Null => "",
            Value::Bool(b) => {
                if *b {
                    "true"
                } else {
                    "false"
                }
            }
            Value::Number(n) => {
                // Number keys never equal a modality name; skip the
                // V8 formatting entirely.
                let _ = n;
                ""
            }
            _ => "",
        };
        if let Some(m) = InputModality::from_input(s)
            && !out.contains(&m)
        {
            out.push(m);
        }
    }
    Ok(out)
}

/// JS object assignment on an insertion-ordered pair list: replace the
/// value at the existing key's position, else append.
fn ordered_insert<K: PartialEq, V>(map: &mut Vec<(K, V)>, key: K, value: V) {
    if let Some((_, v)) = map.iter_mut().find(|(k, _)| *k == key) {
        *v = value;
    } else {
        map.push((key, value));
    }
}

/// Port of `build` (`src/lib/modelCatalog/sync.js`).
///
/// `catalog` is the upstream provider→models JSON document (`&Value` —
/// genuinely arbitrary remote JSON); `entries` are the registered
/// provider/model pairs. See the crate docs for the JS-semantics
/// divergences.
pub fn build_catalog(catalog: &Value, entries: &[CatalogEntry]) -> Result<ModelCatalog, String> {
    // upstream provider key -> local provider keys that resolve to it
    let mut local_ids: HashMap<String, Vec<String>> = HashMap::new();
    for entry in entries {
        let provider_key = entry.provider.clone();
        let upstream_key = provider_alias(&entry.provider)
            .unwrap_or(&entry.provider)
            .to_string();
        let locals = local_ids.entry(upstream_key).or_default();
        if !locals.contains(&provider_key) {
            locals.push(provider_key);
        }
    }

    let catalog_entries = object_entries(catalog)?;

    let mut models: Vec<(String, Vec<InputModality>)> = Vec::new();
    let mut by_provider: HashMap<String, Map<String, Value>> = HashMap::new();

    for (provider_id, provider) in &catalog_entries {
        let locals: Vec<String> = match local_ids.get(provider_id) {
            Some(l) => l.clone(),
            None => vec![provider_id.clone()],
        };

        let mut models_by_id: Map<String, Value> = Map::new();
        // `Object.entries(provider?.models || {})`
        let provider_models = match provider.get("models") {
            Some(m) if !js_falsy(Some(m)) => object_entries(m)?,
            _ => Vec::new(),
        };

        let mut seen: Vec<String> = Vec::new();
        for (model_id, model) in &provider_models {
            let id = base_id(model_id);
            models_by_id.insert(id.clone(), model.clone());
            if seen.contains(&id) {
                continue;
            }
            seen.push(id.clone());

            let declared = declared_modalities(
                model.get("modalities").and_then(|m| m.get("input")),
            )?;
            if !declared.is_empty() {
                for local in &locals {
                    ordered_insert(
                        &mut models,
                        format!("{local}:{id}"),
                        declared.clone(),
                    );
                }
                if !locals.contains(provider_id) {
                    ordered_insert(
                        &mut models,
                        format!("{provider_id}:{id}"),
                        declared.clone(),
                    );
                }
            }
        }
        by_provider.insert(provider_id.clone(), models_by_id);
    }

    let mut providers: Vec<(String, Vec<(String, ProviderDelta)>)> = Vec::new();
    for entry in entries {
        let provider = entry.provider.clone();

        let catalog_has_provider = catalog_entries.iter().any(|(k, _)| *k == provider);
        let upstream = if catalog_has_provider {
            Some(provider.clone())
        } else {
            provider_alias(&provider)
                .filter(|a| catalog_entries.iter().any(|(k, _)| k == a))
                .map(str::to_string)
        };
        let Some(upstream) = upstream else { continue };
        let Some(models_by_id) = by_provider.get(&upstream) else {
            continue;
        };
        // `byProvider[upstream]?.[baseId(model)]`: baseId runs once the
        // provider bucket exists; a non-string model throws inside it.
        let Some(model_str) = entry.model.as_deref() else {
            return Err("modelId.includes is not a function".into());
        };
        let Some(model_entry) = models_by_id.get(&base_id(model_str)) else {
            continue;
        };

        let limit = model_entry.get("limit").cloned().unwrap_or(Value::Null);
        let context = limit.get("context");
        let output = limit.get("output");
        let context_length = entry.context_length.as_ref();

        // `current.contextWindow` / `current.maxOutput` throw a TypeError
        // when `current` is null or undefined — but only on the code path
        // that actually reads them.
        let current_field = |key: &str| -> Result<Option<&Value>, String> {
            match entry.current.as_ref() {
                None => Err("Cannot read properties of undefined".into()),
                Some(Value::Null) => Err("Cannot read properties of null".into()),
                Some(c) => Ok(c.get(key)),
            }
        };

        let mut delta = ProviderDelta::default();
        if js_gt_zero(context)
            && js_falsy(context_length)
            && exceeds_tolerance(context, current_field("contextWindow")?)
        {
            delta.context_window = Some(context.cloned().unwrap_or(Value::Null));
        }
        if js_gt_zero(output) && exceeds_tolerance(output, current_field("maxOutput")?) {
            delta.max_output = Some(output.cloned().unwrap_or(Value::Null));
        }
        if !delta.is_empty() {
            // `(providers[provider] ||= {})[model] = delta` — assignment,
            // not merge.
            let provider_models = providers
                .iter_mut()
                .find(|(p, _)| *p == provider)
                .map(|(_, m)| m);
            match provider_models {
                Some(m) => ordered_insert(m, model_str.to_string(), delta),
                None => providers.push((provider, vec![(model_str.to_string(), delta)])),
            }
        }
    }

    Ok(ModelCatalog { models, providers })
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
