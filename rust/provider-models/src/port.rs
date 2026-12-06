//! The Rust port of `open-sse/providers/models/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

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
static RE_NAME_GROK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^grok-(.+)$").unwrap());
static RE_NAME_DEEPSEEK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^deepseek-(.+)$").unwrap());
static RE_NAME_QWEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^qwen([\d.]+.*)$").unwrap());
static RE_NAME_SPLIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[-_\s]+").unwrap());
static RE_MODEL_ID_NORM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d)-(\d)").unwrap());

// ---- shared JS-semantics helpers ----

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// Property read: only plain objects have named properties in JSON. JS
/// primitives (string/number/bool) yield `undefined` for named access;
/// `null` throws at the call site that lacks `?.`. The wire marker
/// `{"$undefined":true}` counts as `undefined` — i.e. absent here.
fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key).filter(|x| !js_bridge::js::is_undefined(x)),
        _ => None,
    }
}

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

/// JS ToString for template literals / string concatenation.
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

// ---- helpers.js ----

const CODEX_REVIEW_SUFFIX: &str = "-review";

/// Port of `withCodexReviewModels` (`open-sse/providers/models/helpers.js:6`).
pub fn with_codex_review_models(models: Value) -> Result<Value, String> {
    let Value::Array(list) = &models else {
        // `models.flatMap` exists only on arrays (and array-likes); a plain
        // JSON value that isn't an array throws TypeError in JS.
        return Err("models.flatMap is not a function".to_string());
    };
    let mut out: Vec<Value> = Vec::new();
    for model in list {
        // `(model.kind || model.type || "llm")` — plain access, throws on
        // null AND on undefined (the wire marker).
        if model.is_null() {
            return Err("Cannot read properties of null (reading 'kind')".to_string());
        }
        if is_undef(model) {
            return Err("Cannot read properties of undefined (reading 'kind')".to_string());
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

/// Port of `isMuseSparkModel` (`open-sse/providers/models/helpers.js:24`).
pub fn is_muse_spark_model(model_id: Value) -> Result<Value, String> {
    let Some(s) = model_id.as_str() else {
        return Ok(Value::Bool(false));
    };
    if s.is_empty() {
        return Ok(Value::Bool(false));
    }
    Ok(Value::Bool(RE_MUSE_SPARK.is_match(&clean_base(s))))
}

/// Port of `isDeepSeekModel` (`open-sse/providers/models/helpers.js:33`).
pub fn is_deep_seek_model(model_id: Value) -> Result<Value, String> {
    let Some(s) = model_id.as_str() else {
        return Ok(Value::Bool(false));
    };
    if s.is_empty() {
        return Ok(Value::Bool(false));
    }
    Ok(Value::Bool(RE_DEEPSEEK_PREFIX.is_match(&clean_base(s))))
}

/// Port of `isOpencodeFreeTierModel` (`open-sse/providers/models/helpers.js:44`).
pub fn is_opencode_free_tier_model(model_id: Value) -> Result<Value, String> {
    let Some(s) = model_id.as_str() else {
        return Ok(Value::Bool(false));
    };
    if s.is_empty() {
        return Ok(Value::Bool(false));
    }
    Ok(Value::Bool(RE_FREE_SUFFIX.is_match(&clean_base(s))))
}

/// Port of `opencodeFamilyFormats` (`open-sse/providers/models/helpers.js:62`).
pub fn opencode_family_formats(model_id: Value) -> Result<Value, String> {
    let Value::String(s) = &model_id else {
        return Ok(Value::Null);
    };
    if s.is_empty() {
        return Ok(Value::Null);
    }
    // Cleans the whole id — NO last-path-segment split here.
    let base = RE_TRAILING_PAREN.replace(s, "");
    let base = base.trim();
    // (regex, supportedFormats, has targetFormat?, targetFormat)
    let families: [(&Regex, &[&str], Option<&str>); 4] = [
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
            // The JS family object is {match: /re/, supportedFormats, targetFormat?};
            // a RegExp serializes to {} through JSON.stringify.
            let mut m = Map::new();
            m.insert("match".to_string(), Value::Object(Map::new()));
            m.insert(
                "supportedFormats".to_string(),
                Value::Array(formats.iter().map(|f| Value::String((*f).into())).collect()),
            );
            if let Some(t) = target {
                m.insert("targetFormat".to_string(), Value::String(t.into()));
            }
            return Ok(Value::Object(m));
        }
    }
    Ok(Value::Null)
}

// ---- namePatterns.js ----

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

/// Port of `deriveModelName` (`open-sse/providers/models/namePatterns.js:26`).
pub fn derive_model_name(id: Value) -> Result<Value, String> {
    let Some(s) = id.as_str() else {
        return Ok(id);
    };
    // (regex, formatter kind)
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
            return Ok(Value::String(name));
        }
    }
    Ok(Value::String(s.to_string()))
}

// ---- schema.js ----

/// Port of `normalizeModelId` (`open-sse/providers/models/schema.js:7`).
pub fn normalize_model_id(model_id: Value) -> Result<Value, String> {
    match &model_id {
        Value::String(s) => Ok(Value::String(
            RE_MODEL_ID_NORM.replace_all(s, "$1.$2").into_owned(),
        )),
        _ => Ok(model_id),
    }
}

/// Port of `normalizeModel` (`open-sse/providers/models/schema.js:22`).
pub fn normalize_model(raw: Value) -> Result<Value, String> {
    // `typeof raw === "string" ? { id: raw } : raw`
    let model = match &raw {
        Value::String(s) => {
            let mut m = Map::new();
            m.insert("id".to_string(), Value::String(s.clone()));
            Value::Object(m)
        }
        other => other.clone(),
    };
    // `model.name !== undefined` — reading `.name` on null/undefined throws.
    if model.is_null() {
        return Err("Cannot read properties of null (reading 'name')".to_string());
    }
    if is_undef(&model) {
        return Err("Cannot read properties of undefined (reading 'name')".to_string());
    }
    if prop(&model, "name").is_some() {
        return Ok(model);
    }
    let mut obj = spread_object(&model);
    // `name: deriveModelName(model.id)` — a missing/undefined id derives
    // `undefined`, which the wire records as the {$undefined:true} marker.
    let id_val = prop(&model, "id")
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined);
    let name = derive_model_name(id_val)?;
    obj.insert("name".to_string(), name);
    Ok(Value::Object(obj))
}

/// `model?.kind || model?.type || "llm"` — `?.` yields undefined on null.
pub fn model_kind(model: Value) -> Result<Value, String> {
    static LL: LazyLock<Value> = LazyLock::new(|| Value::String("llm".into()));
    if model.is_null() {
        return Ok(LL.clone());
    }
    Ok(first_truthy_or(&model, &["kind", "type"], &LL))
}

/// Port of `modelQuotaFamily` (`open-sse/providers/models/schema.js:32`).
pub fn model_quota_family(model: Value) -> Result<Value, String> {
    static NORM: LazyLock<Value> = LazyLock::new(|| Value::String("normal".into()));
    if model.is_null() {
        return Ok(NORM.clone());
    }
    Ok(first_truthy_or(&model, &["quotaFamily"], &NORM))
}

/// Port of `modelStrip` (`open-sse/providers/models/schema.js:35`).
pub fn model_strip(model: Value) -> Result<Value, String> {
    static EMPTY: LazyLock<Value> = LazyLock::new(|| Value::Array(vec![]));
    if model.is_null() {
        return Ok(EMPTY.clone());
    }
    match prop(&model, "strip") {
        Some(v) if js_truthy(v) => Ok(v.clone()),
        _ => Ok(EMPTY.clone()),
    }
}

/// Port of `modelTargetFormat` (`open-sse/providers/models/schema.js:38`).
pub fn model_target_format(model: Value) -> Result<Value, String> {
    static NULLV: LazyLock<Value> = LazyLock::new(|| Value::Null);
    if model.is_null() {
        return Ok(NULLV.clone());
    }
    match prop(&model, "targetFormat") {
        Some(v) if js_truthy(v) => Ok(v.clone()),
        _ => Ok(NULLV.clone()),
    }
}

/// Port of `modelSupportedFormats` (`open-sse/providers/models/schema.js:46`).
pub fn model_supported_formats(model: Value) -> Result<Value, String> {
    static NULLV: LazyLock<Value> = LazyLock::new(|| Value::Null);
    if model.is_null() {
        return Ok(NULLV.clone());
    }
    match prop(&model, "supportedFormats") {
        Some(v) if js_truthy(v) => Ok(v.clone()),
        _ => Ok(NULLV.clone()),
    }
}
