//! Qoder model routing helpers — real-Rust port of the sync exports of
//! 9router `open-sse/services/qoderModels.js` (`isQoderPat`,
//! `routableQoderModels`), migrated off the rust-anything
//! JS-semantics scaffold. Reference behavior: the JS adapter at
//! `js/9router/open-sse/services/qoderModels.js` (the async
//! resolve/invalidate/clear exports and the PAT/job-token caches stay
//! JS-side and are not part of this crate).
//!
//! Semantics, mirroring the recorded JS original:
//! - `is_qoder_pat(token)` — `token.starts_with("pt-")`.
//! - `routable_qoder_models(catalog)` builds the routable list:
//!   static fallbacks `smodel`/`Sonus` and `cmodel`/`Cantus` first
//!   (skipped when the id already appears in the catalog), then
//!   `catalog.models` entries with a truthy `id` (`name: m.name ||
//!   m.id`, `hidden: false`), then `catalog.rawConfigs` entries
//!   (`name: cfg?.display_name || key`, `hidden: true`). Dedup is a
//!   `Set` (SameValueZero): strings by content, numbers by value,
//!   `null` equals `null`, objects/arrays never equal each other.
//!
//! Typed-domain choices (the JS wire accepted `unknown`):
//! - `catalog` is `Option<&QoderCatalog>` — `None` models a falsy
//!   catalog (`null`/`undefined`/`0`/`false`/`""`) which yields `[]`.
//!   A truthy non-object catalog (`5`, `"x"`, `true`, `[…]`) has no
//!   `models`/`rawConfigs` members in JS and produces the two static
//!   entries — `Some(QoderCatalog::default())` is equivalent.
//! - `models` is `Option<&[Value]>` — `None`/absent models JS
//!   `undefined`/falsy (`catalog.models || []` → `[]`). JS iterates
//!   arrays element-wise; each element's `id`/`name` are read only
//!   when the element is a plain object (`m?.id` on primitives is
//!   `undefined`).
//! - `raw_configs` is `Option<RawConfigs>`: `Map` models a JS `Map`
//!   (keys iterate as strings in insertion order; entries iterate as
//!   `[key, cfg]` pairs) and `Entries` models a JS `Array` of pairs
//!   (`.keys()` yields numeric indices `0..n`, elements are
//!   destructured as `[key, cfg]`).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (88 cases) through the typed
//! API; `tests/unit.rs` covers the domain semantics.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Plain-JSON domain.** Wire-marker objects (`{"$undefined":…}`,
//!   `{"$num":…}`, `{"$utf16":…}`, `{"$bytes":…}`, `{"$map":…}`,
//!   `{"$set":…}`, `{"$date":…}`, `{"$aliasproto":…}`) are a
//!   rust-anything transport artifact; the typed API treats them as
//!   ordinary objects. Recorded cases containing markers are skipped
//!   and counted.
//! - **`rawConfigs` as a JSON object** is a JS plain object in the
//!   recorded domain — it has no `.keys()`/iterator and the original
//!   raises `TypeError: catalog.rawConfigs.keys is not a function…`.
//!   `RawConfigs::Map` instead models a JS `Map` (the wire's `$map`
//!   marker), whose keys iterate as strings in insertion order —
//!   recorded `Map` cases carry markers and are skipped. Plain-object
//!   `rawConfigs` recorded cases are likewise skipped as a documented
//!   divergence (the typed domain has no error-for-object variant).
//! - **Non-array `models`** (`"ab"`, `5`, `{…}`, `true`) throws
//!   `TypeError: (catalog.models || []).map is not a function…` in
//!   JS; the typed `&[Value]` domain cannot express them — such
//!   recorded cases are skipped.
//! - **Non-`Map`/`Array` `rawConfigs`** (string/number/bool) throws
//!   the same `keys` TypeError in JS; unrepresentable — skipped.
//! - **Non-string `isQoderPat` arguments** return `false` in JS;
//!   the typed `&str` signature cannot express them — skipped.
//! - **`undefined` members** (`m.id` absent, `cfg.display_name`
//!   absent) model as `None` and fall through to the `||` fallback.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/services/qoderModels.js` keep working during
//! the JS→Rust transition. The scaffold is slated for deletion — see
//! the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition
// module retains the scaffold's `unsafe` buffer access, so the crate
// cannot carry `#![forbid(unsafe_code)]` until that feature is deleted.

use serde_json::{Map, Value, json};

// ---- JS-semantics helpers (plain JSON only) --------------------------------

/// JS truthiness for plain JSON values.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// `obj?.key` — boxed reads on primitives miss; never throws.
fn safe_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

/// JS `Set` membership (SameValueZero) for plain JSON: primitives by
/// value (`NaN` equals `NaN`), objects/arrays by identity — distinct
/// values never compare equal, `null` equals `null`.
fn set_has(set: &[Value], v: &Value) -> bool {
    set.iter().any(|s| same_value_zero(s, v))
}

fn same_value_zero(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap_or(f64::NAN), y.as_f64().unwrap_or(f64::NAN));
            x == y || (x.is_nan() && y.is_nan())
        }
        (Value::String(x), Value::String(y)) => x == y,
        // Arrays/objects are reference types — two distinct JSON values
        // are never the same object.
        _ => false,
    }
}

fn set_add(set: &mut Vec<Value>, v: Value) {
    if !set_has(set, &v) {
        set.push(v);
    }
}

// ---- public types -------------------------------------------------------------

/// One routable model entry — the JS `{ id, name, hidden }` shape.
/// `id`/`name` keep their JSON type (the original echoes whatever the
/// catalog carried, including numbers and objects).
#[derive(Debug, Clone, PartialEq)]
pub struct RoutableModel {
    pub id: Value,
    pub name: Value,
    pub hidden: bool,
}

impl RoutableModel {
    /// The JS-shaped result object (key order matches the original).
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("id".into(), self.id.clone());
        m.insert("name".into(), self.name.clone());
        m.insert("hidden".into(), Value::Bool(self.hidden));
        Value::Object(m)
    }
}

/// `catalog.rawConfigs` in the typed domain.
#[derive(Debug, Clone, Copy)]
pub enum RawConfigs<'a> {
    /// JS `Map` semantics: `.keys()` yields the string keys in
    /// insertion order; iteration yields `[key, cfg]` pairs.
    Map(&'a Map<String, Value>),
    /// JS `Array` semantics: `.keys()` yields numeric indices
    /// `0..len`; iteration yields the elements, each destructured as
    /// `[key, cfg]`.
    Entries(&'a [Value]),
}

/// The `catalog` argument of `routableQoderModels`.
#[derive(Debug, Default, Clone, Copy)]
pub struct QoderCatalog<'a> {
    /// `catalog.models` — absent/`None` models JS `undefined`/falsy.
    pub models: Option<&'a [Value]>,
    /// `catalog.rawConfigs` — absent/`None` models JS
    /// `undefined`/falsy.
    pub raw_configs: Option<RawConfigs<'a>>,
}

// ---- exports ------------------------------------------------------------------

/// `isQoderPat(token)` — `typeof token === "string" &&
/// token.startsWith("pt-")`. Non-string tokens return `false` in JS;
/// the typed `&str` signature cannot express them.
pub fn is_qoder_pat(token: &str) -> bool {
    token.starts_with("pt-")
}

/// `QODER_STATIC_MODEL_CONFIGS` — only `display_name` is read by the
/// router (snapshot of `open-sse/shared/qoder/constants.js`).
const STATIC_CONFIGS: &[(&str, &str)] = &[("smodel", "Sonus"), ("cmodel", "Cantus")];

/// `routableQoderModels(catalog)`.
///
/// `None` (falsy catalog) → `[]`. Otherwise the static fallbacks are
/// emitted unless their id already appears in the catalog keys, then
/// model entries, then raw-config entries.
pub fn routable_qoder_models(
    catalog: Option<&QoderCatalog>,
) -> Result<Vec<RoutableModel>, String> {
    let Some(cat) = catalog else {
        return Ok(Vec::new());
    };
    routable_inner(cat.models, cat.raw_configs)
}

fn routable_inner(
    models: Option<&[Value]>,
    raw_configs: Option<RawConfigs>,
) -> Result<Vec<RoutableModel>, String> {
    // catalogKeys = new Set([...models.map(m => m?.id),
    //   ...(rawConfigs ? [...rawConfigs.keys()] : [])])
    let mut catalog_keys: Vec<Value> = Vec::new();
    if let Some(models) = models {
        for m in models {
            if let Some(id) = safe_prop(m, "id") {
                set_add(&mut catalog_keys, id.clone());
            }
        }
    }
    if let Some(rc) = raw_configs {
        match rc {
            RawConfigs::Map(map) => {
                for k in map.keys() {
                    set_add(&mut catalog_keys, Value::String(k.clone()));
                }
            }
            RawConfigs::Entries(entries) => {
                for i in 0..entries.len() {
                    set_add(&mut catalog_keys, json!(i as f64));
                }
            }
        }
    }

    let mut out: Vec<RoutableModel> = Vec::new();
    let mut seen: Vec<Value> = Vec::new();

    // Static fallback keys first (Object.entries order: smodel, cmodel).
    for (key, display_name) in STATIC_CONFIGS {
        let key_v = Value::String((*key).to_string());
        if set_has(&seen, &key_v) || set_has(&catalog_keys, &key_v) {
            continue;
        }
        seen.push(key_v.clone());
        out.push(RoutableModel {
            id: key_v,
            name: Value::String((*display_name).to_string()),
            hidden: false,
        });
    }

    // `for (const m of catalog.models || [])`
    if let Some(models) = models {
        for m in models {
            let Some(id) = safe_prop(m, "id").filter(|v| js_truthy(v)) else {
                continue;
            };
            let id = (*id).clone();
            if set_has(&seen, &id) {
                continue;
            }
            seen.push(id.clone());
            // `name: m.name || m.id`
            let name = match safe_prop(m, "name") {
                Some(n) if js_truthy(n) => n.clone(),
                _ => id.clone(),
            };
            out.push(RoutableModel {
                id,
                name,
                hidden: false,
            });
        }
    }

    // `for (const [key, cfg] of catalog.rawConfigs || [])`
    if let Some(rc) = raw_configs {
        // Each item destructures as `[key, cfg]`.
        let pairs: Vec<(Value, Value)> = match rc {
            RawConfigs::Map(map) => map
                .iter()
                .map(|(k, v)| (Value::String(k.clone()), v.clone()))
                .collect(),
            RawConfigs::Entries(entries) => entries
                .iter()
                .map(|item| destructure_pair(item))
                .collect::<Result<Vec<_>, _>>()?,
        };
        for (key, cfg) in pairs {
            if !js_truthy(&key) || set_has(&seen, &key) {
                continue;
            }
            seen.push(key.clone());
            // `name: cfg?.display_name || key`
            let name = match safe_prop(&cfg, "display_name") {
                Some(d) if js_truthy(d) => d.clone(),
                _ => key.clone(),
            };
            out.push(RoutableModel {
                id: key,
                name,
                hidden: true,
            });
        }
    }

    Ok(out)
}

/// `const [key, cfg] = item` destructuring for a `RawConfigs::Entries`
/// element — JS array destructuring also iterates strings (first two
/// code points become `key`/`cfg`); numbers/booleans/null/objects are
/// not iterable and raise `.for is not iterable`.
fn destructure_pair(item: &Value) -> Result<(Value, Value), String> {
    match item {
        Value::Array(pair) => Ok((
            pair.first().cloned().unwrap_or(Value::Null),
            pair.get(1).cloned().unwrap_or(Value::Null),
        )),
        Value::String(s) => {
            let mut chars = s.chars();
            Ok((
                chars
                    .next()
                    .map(|c| Value::String(c.to_string()))
                    .unwrap_or(Value::Null),
                chars
                    .next()
                    .map(|c| Value::String(c.to_string()))
                    .unwrap_or(Value::Null),
            ))
        }
        _ => Err(".for is not iterable".to_string()),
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
