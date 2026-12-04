//! Model-catalog helpers — real-Rust port of the sync exports of
//! 9router `open-sse/providers/models/` (`helpers.js`, `namePatterns.js`,
//! `schema.js`), migrated off the rust-anything JS-semantics scaffold.
//!
//! Exports (JS names in parentheses):
//! - [`with_codex_review_models`] — `withCodexReviewModels(models)`:
//!   duplicates every `kind|type == "llm"` model without an `-review` id
//!   suffix, appending a `{...model, id+"-review", name+" Review",
//!   upstreamModelId, quotaFamily:"review"}` variant after each.
//! - [`is_muse_spark_model`] / [`is_deep_seek_model`] /
//!   [`is_opencode_free_tier_model`] — model-id regex predicates on the
//!   cleaned base id (trailing `(…)` group stripped, last `/` segment).
//! - [`opencode_family_formats`] — `opencodeFamilyFormats(modelId)` →
//!   [`OpencodeFamilyFormat`] or `None`.
//! - [`derive_model_name`] — `deriveModelName(id)` → display name;
//!   non-string ids are echoed back unchanged (JS identity return).
//! - [`normalize_model_id`] — `normalizeModelId` → `\d-\d` → `\d.\d`
//!   inside strings; non-strings echoed.
//! - [`normalize_model`] — `normalizeModel(raw)` → object with `name`
//!   derived when absent; string `raw` wraps as `{id: raw}`.
//! - [`model_kind`] / [`model_quota_family`] / [`model_strip`] /
//!   [`model_target_format`] / [`model_supported_formats`] — schema.js
//!   accessors (`model?.x || default` / `model === null` short-circuits).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (156 cases) through the typed
//! API; `tests/unit.rs` covers the domain semantics.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Plain-JSON domain.** Wire-marker objects (`{"$undefined":…}`,
//!   `{"$num":…}`, `{"$utf16":…}`, `{"$bigint":…}`, …) are a
//!   rust-anything transport artifact; the typed API treats them as
//!   ordinary objects. Recorded cases containing markers are skipped
//!   and counted. Consequences: a `{"$undefined":true}` member counts as
//!   PRESENT (JS `undefined` would be absent), and JS `undefined`
//!   arguments are modeled by callers as `Value::Null` only where the
//!   JS source treats null and undefined identically — otherwise the
//!   case is unreachable through plain JSON.
//! - **`OpencodeFamilyFormat`** drops the JS family object's `match`
//!   RegExp member (serializes to `{}` through JSON anyway); `to_value()`
//!   reproduces the recorded wire shape for replay.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/providers/models/` keep working during the
//! JS→Rust transition. The scaffold is slated for deletion — see the
//! feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition
// module retains the scaffold's `unsafe` buffer access, so the crate
// cannot carry `#![forbid(unsafe_code)]` until that feature is deleted.

use regex::Regex;
use serde_json::{Map, Value};
use std::sync::LazyLock;

static RE_TRAILING_PAREN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\([^()]+\)\s*$").unwrap());
static RE_MUSE_SPARK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^muse[-_]?spark(?:$|[-_:.\s])").unwrap());
static RE_DEEPSEEK_PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^deepseek-").unwrap());
static RE_FREE_SUFFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)-free$").unwrap());
static RE_OPENCODE_GROK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(grok|gpt|muse[-_]?spark)").unwrap());
static RE_OPENCODE_DEEPSEEK_V4: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^deepseek-v4-(pro|flash)").unwrap());
static RE_OPENCODE_MINIMAX_QWEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(minimax|qwen)").unwrap());
static RE_OPENCODE_CLAUDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^claude-").unwrap());
static RE_NAME_KIMI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^kimi-k(\d+(?:\.\d+)?)(-thinking)?$").unwrap());
static RE_NAME_GLM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^glm-(\d+(?:\.\d+)?)(v)?$").unwrap());
static RE_NAME_MINIMAX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^minimax-m(\d+(?:\.\d+)?)$").unwrap());
static RE_NAME_GPT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^gpt-(.+)$").unwrap());
static RE_NAME_GEMINI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^gemini-(.+)$").unwrap());
static RE_NAME_GROK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^grok-(.+)$").unwrap());
static RE_NAME_DEEPSEEK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^deepseek-(.+)$").unwrap());
static RE_NAME_QWEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^qwen([\d.]+.*)$").unwrap());
static RE_NAME_SPLIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[-_\s]+").unwrap());
static RE_MODEL_ID_NORM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d)-(\d)").unwrap());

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

/// Property read on a plain data object; primitives yield `None`.
fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

/// JS ToString for template literals / string concatenation (plain JSON).
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => {
            let f = n.as_f64().unwrap_or(f64::NAN);
            if f.is_nan() {
                "NaN".to_string()
            } else if f == f64::INFINITY {
                "Infinity".to_string()
            } else if f == f64::NEG_INFINITY {
                "-Infinity".to_string()
            } else if f == 0.0 {
                "0".to_string()
            } else if f.fract() == 0.0 && f.abs() < 1e21 {
                format!("{}", f as i64)
            } else {
                format!("{f}")
            }
        }
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                other => js_to_string(other),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// `{...model}` spread into an object: objects clone, strings/arrays become
/// index-keyed objects, other primitives become {}.
fn spread_object(v: &Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m.clone(),
        Value::String(s) => s
            .chars()
            .enumerate()
            .map(|(i, c)| (i.to_string(), Value::String(c.to_string())))
            .collect(),
        Value::Array(a) => a
            .iter()
            .enumerate()
            .map(|(i, x)| (i.to_string(), x.clone()))
            .collect(),
        _ => Map::new(),
    }
}

/// `modelId.replace(/\([^()]+\)\s*$/, "").trim()` then last `/` segment.
fn clean_base(model_id: &str) -> String {
    let no_paren = RE_TRAILING_PAREN.replace(model_id, "");
    let trimmed = no_paren.trim();
    match trimmed.rfind('/') {
        Some(i) => trimmed[i + 1..].to_string(),
        None => trimmed.to_string(),
    }
}

/// `a || b || default` with JS truthiness over named props.
fn first_truthy_or<'a>(v: &'a Value, keys: &[&str], default: &'a Value) -> Value {
    for k in keys {
        if let Some(p) = prop(v, k)
            && js_truthy(p)
        {
            return p.clone();
        }
    }
    default.clone()
}

fn title_case(s: &str) -> String {
    RE_NAME_SPLIT
        .split(s)
        .filter(|w| !w.is_empty())
        .map(|w| {
            let first = w.chars().next();
            match first {
                Some(c) if c.is_ascii_digit() => w.to_string(),
                Some(c) => {
                    let up: String = c.to_uppercase().collect();
                    up + &w[c.len_utf8()..]
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// ---- helpers.js --------------------------------------------------------------

const CODEX_REVIEW_SUFFIX: &str = "-review";

/// `withCodexReviewModels(models)` — `models.flatMap` exists only on
/// arrays; a non-array throws the recorded TypeError text.
pub fn with_codex_review_models(models: &Value) -> Result<Value, String> {
    let Value::Array(list) = models else {
        return Err("models.flatMap is not a function".to_string());
    };
    let mut out: Vec<Value> = Vec::new();
    for model in list {
        // `(model.kind || model.type || "llm")` — plain access, throws on
        // null (JS `undefined` items are unrepresentable in plain JSON).
        if model.is_null() {
            return Err("Cannot read properties of null (reading 'kind')".to_string());
        }
        let kind = first_truthy_or(model, &["kind", "type"], &Value::String("llm".into()));
        // `!== "llm"` is a strict comparison: only the exact string counts.
        if kind.as_str() != Some("llm") {
            out.push(model.clone());
            continue;
        }
        // `model.id.endsWith(...)` — throws when id is missing or non-string.
        let id_str = match prop(model, "id") {
            Some(Value::String(s)) => s.clone(),
            Some(_) => return Err("model.id.endsWith is not a function".to_string()),
            None => {
                return Err("Cannot read properties of undefined (reading 'endsWith')".to_string());
            }
        };
        if id_str.ends_with(CODEX_REVIEW_SUFFIX) {
            out.push(model.clone());
            continue;
        }
        // `{...model, id, name, upstreamModelId, quotaFamily}` — flatMap
        // returns [model, variant] in that order.
        let mut obj = spread_object(model);
        obj.insert(
            "id".to_string(),
            Value::String(format!("{id_str}{CODEX_REVIEW_SUFFIX}")),
        );
        let name_str = prop(model, "name")
            .map(js_to_string)
            .unwrap_or_else(|| "undefined".into());
        obj.insert(
            "name".to_string(),
            Value::String(format!("{name_str} Review")),
        );
        let up = prop(model, "upstreamModelId");
        let up_val = match up {
            Some(v) if js_truthy(v) => v.clone(),
            _ => prop(model, "id").cloned().unwrap_or(Value::Null),
        };
        obj.insert("upstreamModelId".to_string(), up_val);
        obj.insert("quotaFamily".to_string(), Value::String("review".into()));
        out.push(model.clone());
        out.push(Value::Object(obj));
    }
    Ok(Value::Array(out))
}

/// `isMuseSparkModel(modelId)` — non-string/empty ids → `false`.
pub fn is_muse_spark_model(model_id: &Value) -> bool {
    let Some(s) = model_id.as_str() else {
        return false;
    };
    if s.is_empty() {
        return false;
    }
    RE_MUSE_SPARK.is_match(&clean_base(s))
}

/// `isDeepSeekModel(modelId)` — non-string/empty ids → `false`.
pub fn is_deep_seek_model(model_id: &Value) -> bool {
    let Some(s) = model_id.as_str() else {
        return false;
    };
    if s.is_empty() {
        return false;
    }
    RE_DEEPSEEK_PREFIX.is_match(&clean_base(s))
}

/// `isOpencodeFreeTierModel(modelId)` — non-string/empty ids → `false`.
pub fn is_opencode_free_tier_model(model_id: &Value) -> bool {
    let Some(s) = model_id.as_str() else {
        return false;
    };
    if s.is_empty() {
        return false;
    }
    RE_FREE_SUFFIX.is_match(&clean_base(s))
}

/// One matched opencode model family from [`opencode_family_formats`].
/// `supported_formats`/`target_format` are `'static` — the family table is
/// fixed. The JS family's `match` RegExp member is dropped (it serializes
/// to `{}` through JSON anyway); [`OpencodeFamilyFormat::to_value`]
/// reproduces that recorded shape.
#[derive(Debug, Clone, PartialEq)]
pub struct OpencodeFamilyFormat {
    pub supported_formats: Vec<&'static str>,
    pub target_format: Option<&'static str>,
}

impl OpencodeFamilyFormat {
    /// The recorded JS wire shape: `{match: {}, supportedFormats,
    /// targetFormat?}`.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("match".to_string(), Value::Object(Map::new()));
        m.insert(
            "supportedFormats".to_string(),
            Value::Array(
                self.supported_formats
                    .iter()
                    .map(|f| Value::String((*f).into()))
                    .collect(),
            ),
        );
        if let Some(t) = self.target_format {
            m.insert("targetFormat".to_string(), Value::String(t.into()));
        }
        Value::Object(m)
    }
}

/// `opencodeFamilyFormats(modelId)` → matched family or `None`
/// (JS `null`). Non-string/empty ids → `None`.
pub fn opencode_family_formats(model_id: &Value) -> Option<OpencodeFamilyFormat> {
    let Value::String(s) = model_id else {
        return None;
    };
    if s.is_empty() {
        return None;
    }
    // Cleans the whole id — NO last-path-segment split here.
    let no_paren = RE_TRAILING_PAREN.replace(s, "");
    let base = no_paren.trim();
    let families: [(&Regex, &[&'static str], Option<&'static str>); 4] = [
        (
            &RE_OPENCODE_GROK,
            &["openai-responses"],
            Some("openai-responses"),
        ),
        (
            &RE_OPENCODE_DEEPSEEK_V4,
            &["openai", "claude", "openai-responses"],
            None,
        ),
        (&RE_OPENCODE_MINIMAX_QWEN, &["openai", "claude"], None),
        (&RE_OPENCODE_CLAUDE, &["claude"], None),
    ];
    for (re, formats, target) in families {
        if re.is_match(base) {
            return Some(OpencodeFamilyFormat {
                supported_formats: formats.to_vec(),
                target_format: target,
            });
        }
    }
    None
}

// ---- namePatterns.js ---------------------------------------------------------

/// `deriveModelName(id)` — non-string ids are returned unchanged
/// (the JS identity return).
pub fn derive_model_name(id: &Value) -> Value {
    let Some(s) = id.as_str() else {
        return id.clone();
    };
    let patterns: [(&Regex, u8); 8] = [
        (&RE_NAME_KIMI, 0),
        (&RE_NAME_GLM, 1),
        (&RE_NAME_MINIMAX, 2),
        (&RE_NAME_GPT, 3),
        (&RE_NAME_GEMINI, 4),
        (&RE_NAME_GROK, 5),
        (&RE_NAME_DEEPSEEK, 6),
        (&RE_NAME_QWEN, 7),
    ];
    for (re, kind) in patterns {
        if let Some(caps) = re.captures(s) {
            let m1 = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            let name = match kind {
                0 => {
                    let thinking = caps.get(2).map(|m| m.as_str()).unwrap_or("");
                    format!(
                        "Kimi K{m1}{}",
                        if thinking.is_empty() { "" } else { " Thinking" }
                    )
                }
                1 => {
                    let v = caps.get(2).map(|m| m.as_str()).unwrap_or("");
                    format!("GLM {m1}{}", if v.is_empty() { "" } else { "V (Vision)" })
                }
                2 => format!("MiniMax M{m1}"),
                3 => format!("GPT {}", title_case(m1)),
                4 => format!("Gemini {}", title_case(m1)),
                5 => format!("Grok {}", title_case(m1)),
                6 => format!("DeepSeek {}", title_case(m1)),
                _ => format!("Qwen {}", title_case(m1)),
            };
            return Value::String(name);
        }
    }
    Value::String(s.to_string())
}

// ---- schema.js ---------------------------------------------------------------

/// `normalizeModelId(modelId)` — `\d-\d` → `\d.\d` inside strings;
/// non-strings echoed unchanged.
pub fn normalize_model_id(model_id: &Value) -> Value {
    match model_id {
        Value::String(s) => Value::String(RE_MODEL_ID_NORM.replace_all(s, "$1.$2").into_owned()),
        _ => model_id.clone(),
    }
}

/// `normalizeModel(raw)` → model object with `name` derived when absent.
/// `raw` string wraps as `{id: raw}`; a `null` raw throws the recorded
/// TypeError (`model.name` read). JS `undefined` raw is unrepresentable.
pub fn normalize_model(raw: &Value) -> Result<Value, String> {
    // `typeof raw === "string" ? { id: raw } : raw`
    let model = match raw {
        Value::String(s) => {
            let mut m = Map::new();
            m.insert("id".to_string(), Value::String(s.clone()));
            Value::Object(m)
        }
        other => other.clone(),
    };
    // `model.name !== undefined` — reading `.name` on null throws.
    if model.is_null() {
        return Err("Cannot read properties of null (reading 'name')".to_string());
    }
    if prop(&model, "name").is_some() {
        return Ok(model);
    }
    let mut obj = spread_object(&model);
    // `name: deriveModelName(model.id)` — a missing id derives `undefined`,
    // which JSON cannot express; plain JSON models it as absent → the
    // derived name is `derive_model_name` of a missing member. JS inserts
    // the `undefined` member (invisible to JSON.stringify); we omit it.
    let name = match prop(&model, "id") {
        Some(id) => derive_model_name(id),
        None => return Ok(Value::Object(obj)),
    };
    obj.insert("name".to_string(), name);
    Ok(Value::Object(obj))
}

/// `model?.kind || model?.type || "llm"` — `?.` yields undefined on null.
pub fn model_kind(model: &Value) -> Value {
    static LL: LazyLock<Value> = LazyLock::new(|| Value::String("llm".into()));
    if model.is_null() {
        return LL.clone();
    }
    first_truthy_or(model, &["kind", "type"], &LL)
}

/// `modelQuotaFamily(model)` — `model === null` → `"normal"`, else
/// `model.quotaFamily || "normal"`.
pub fn model_quota_family(model: &Value) -> Value {
    static NORM: LazyLock<Value> = LazyLock::new(|| Value::String("normal".into()));
    if model.is_null() {
        return NORM.clone();
    }
    first_truthy_or(model, &["quotaFamily"], &NORM)
}

/// `modelStrip(model)` — `model === null` → `[]`, else truthy
/// `model.strip` or `[]`.
pub fn model_strip(model: &Value) -> Value {
    static EMPTY: LazyLock<Value> = LazyLock::new(|| Value::Array(vec![]));
    if model.is_null() {
        return EMPTY.clone();
    }
    match prop(model, "strip") {
        Some(v) if js_truthy(v) => v.clone(),
        _ => EMPTY.clone(),
    }
}

/// `modelTargetFormat(model)` — `model === null` → `null`, else truthy
/// `model.targetFormat` or `null`.
pub fn model_target_format(model: &Value) -> Value {
    if model.is_null() {
        return Value::Null;
    }
    match prop(model, "targetFormat") {
        Some(v) if js_truthy(v) => v.clone(),
        _ => Value::Null,
    }
}

/// `modelSupportedFormats(model)` — `model === null` → `null`, else
/// truthy `model.supportedFormats` or `null`.
pub fn model_supported_formats(model: &Value) -> Value {
    if model.is_null() {
        return Value::Null;
    }
    match prop(model, "supportedFormats") {
        Some(v) if js_truthy(v) => v.clone(),
        _ => Value::Null,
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
pub mod wire;
