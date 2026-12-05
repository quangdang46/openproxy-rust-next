//! Typed API for `open-sse/services/kimchiModels.js`.
//!
//! Two pure exports are ported:
//! - [`build_kimchi_models_url`] — `normalizeKimchiEndpoint` +
//!   `buildKimchiModelsUrl`: non-string/blank endpoint →
//!   `https://llm.kimchi.dev`, trailing `/`s stripped, then
//!   `/v1/models/metadata?include_in_cli=true` appended.
//! - [`normalize_kimchi_model`] — `normalizeKimchiModel(item)`: returns
//!   `None` for non-object items or items whose `slug || id || model ||
//!   name` chain does not yield a non-blank string; otherwise returns the
//!   `{...item}` spread plus normalized `id`, `name`, `provider`,
//!   `upstreamProvider`, `reasoning`, `inputModalities`, `kind`, `type`,
//!   `capabilities`, optional `contextLength`/`maxOutputTokens`, and
//!   `compat` when the provider is exactly `"anthropic"`.
//!
//! The normalized model is an open-ended object (all input props are
//! preserved), so it is returned as `serde_json::Value`. JS-only wire
//! markers (`$utf16`, `$num`, `$map`, …) are out of scope for the typed
//! domain; `napi-compat` keeps the mass-bridged scaffold for the JS
//! wrapper until it is retired.

// ---- typed implementation ------------------------------------------------------

use serde_json::{Map, Value, json};

const KIMCHI_API: &str = "https://llm.kimchi.dev";

/// JS `String.prototype.trim` whitespace (incl. U+FEFF).
fn is_js_ws(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_ws)
}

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

/// `String(v)` for the plain-JSON subset.
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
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
        Value::Object(_) => "[object Object]".into(),
    }
}

/// JS `ToNumber`/`Number(v)` for plain JSON.
fn js_to_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => js_str_to_number(s),
        Value::Array(items) => {
            let joined = items
                .iter()
                .map(|x| {
                    if x.is_null() {
                        String::new()
                    } else {
                        js_to_string(x)
                    }
                })
                .collect::<Vec<_>>()
                .join(",");
            js_str_to_number(&joined)
        }
        Value::Object(_) => f64::NAN,
    }
}

/// JS `ToNumber(string)`: trimmed string must be a valid numeric literal.
fn js_str_to_number(s: &str) -> f64 {
    let t = js_trim(s);
    if t.is_empty() {
        return 0.0;
    }
    let (neg, rest) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let body = if rest.eq_ignore_ascii_case("infinity") {
        f64::INFINITY
    } else if let Some(hex) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) {
        if !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            u64::from_str_radix(hex, 16)
                .map(|v| v as f64)
                .unwrap_or(f64::NAN)
        } else {
            f64::NAN
        }
    } else if is_js_decimal_literal(rest) {
        rest.parse::<f64>().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    };
    if body.is_nan() {
        f64::NAN
    } else if neg {
        -body
    } else {
        body
    }
}

fn is_js_decimal_literal(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    let mut int_digits = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        int_digits += 1;
    }
    let mut frac_digits = 0;
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            frac_digits += 1;
        }
    }
    if int_digits == 0 && frac_digits == 0 {
        return false;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let exp_start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == exp_start {
            return false;
        }
    }
    i == b.len()
}

/// JS number → JSON value: integer-valued f64 emit as integers.
fn js_num(n: f64) -> Value {
    if n.is_finite() && n.fract() == 0.0 && n >= i64::MIN as f64 && n <= i64::MAX as f64 {
        Value::from(n as i64)
    } else {
        serde_json::Number::from_f64(n).map_or(Value::Null, Value::Number)
    }
}

/// `obj[key]` for plain JSON objects; primitives box to `undefined`.
fn get_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

/// First JS-truthy of `obj[k1] || obj[k2] || …`.
fn first_truthy<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    keys.iter()
        .filter_map(|k| get_prop(v, k))
        .find(|p| js_truthy(p))
}

/// Canonical JS array-index key → numeric value; these sort before all
/// other own keys in `Object.entries`/spread order.
fn js_array_index(k: &str) -> Option<u32> {
    if k.is_empty() || k.len() > 10 || (k.len() > 1 && k.starts_with('0')) {
        return None;
    }
    if !k.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u64 = k.parse().ok()?;
    (n < 4_294_967_295).then_some(n as u32)
}

/// Own enumerable entries in JS spread order.
fn ordered_entries(o: &Map<String, Value>) -> Vec<(&String, &Value)> {
    let mut idx: Vec<(u32, &String, &Value)> = Vec::new();
    let mut rest: Vec<(&String, &Value)> = Vec::new();
    for (k, v) in o {
        match js_array_index(k) {
            Some(n) => idx.push((n, k, v)),
            None => rest.push((k, v)),
        }
    }
    idx.sort_by_key(|(n, ..)| *n);
    idx.into_iter()
        .map(|(.., k, v)| (k, v))
        .chain(rest)
        .collect()
}

/// `Number(limits.a || item.b || item.c) || undefined` — first JS-truthy
/// candidate, `Number()` coerced; falsy numeric result → `None`.
fn coerce_number_chain(candidates: &[Option<&Value>]) -> Option<f64> {
    let v = candidates.iter().flatten().find(|v| js_truthy(v))?;
    let n = js_to_number(v);
    (n != 0.0 && !n.is_nan()).then_some(n)
}

/// `buildKimchiModelsUrl(endpoint)`.
///
/// `endpoint: None` models the JS non-string case (`typeof endpoint !==
/// "string"` → `""`). The endpoint is trimmed; blank → `KIMCHI_API`;
/// trailing `/`s stripped; `/v1/models/metadata?include_in_cli=true`
/// appended.
pub fn build_kimchi_models_url(endpoint: Option<&str>) -> String {
    let mut base = endpoint.unwrap_or("").trim_matches(is_js_ws).to_string();
    if base.is_empty() {
        base = KIMCHI_API.to_string();
    }
    while base.ends_with('/') {
        base.pop();
    }
    format!("{base}/v1/models/metadata?include_in_cli=true")
}

/// `normalizeKimchiModel(item)` → normalized model object, or `None`
/// (JS `null`) when the item is not a plain object or its id chain is
/// absent/blank.
pub fn normalize_kimchi_model(item: &Value) -> Option<Value> {
    // `!item || typeof item !== "object"` → null. Arrays have no named
    // props in JSON, so they fall through to the id chain and miss.
    if !matches!(item, Value::Object(_)) {
        return None;
    }

    // `item.slug || item.id || item.model || item.name` — first truthy;
    // must be a string, then JS-trimmed non-empty.
    let id_val = first_truthy(item, &["slug", "id", "model", "name"])?;
    let id_str = match id_val {
        Value::String(s) => s.clone(),
        _ => return None,
    };
    let id_trimmed = js_trim(&id_str).to_string();
    if id_trimmed.is_empty() {
        return None;
    }

    // input_modalities: exact "text"/"image" strings only (no trim).
    let input_modalities: Vec<Value> = match get_prop(item, "input_modalities") {
        Some(Value::Array(items)) => items
            .iter()
            .filter(|v| matches!(v, Value::String(s) if s == "text" || s == "image"))
            .cloned()
            .collect(),
        _ => Vec::new(),
    };

    // `item.limits && typeof item.limits === "object"` — else `{}`.
    let limits_empty = Value::Null;
    let limits: &Value = match get_prop(item, "limits") {
        Some(l) if js_truthy(l) && matches!(l, Value::Object(_)) => l,
        _ => &limits_empty,
    };

    let context_length = coerce_number_chain(&[
        get_prop(limits, "context_window"),
        get_prop(item, "contextLength"),
        get_prop(item, "context_length"),
    ]);
    let max_output_tokens = coerce_number_chain(&[
        get_prop(limits, "max_output_tokens"),
        get_prop(item, "maxOutputTokens"),
        get_prop(item, "max_output_tokens"),
    ]);

    let upstream_provider = match get_prop(item, "provider") {
        Some(Value::String(s)) => s.clone(),
        _ => String::new(),
    };
    let reasoning = matches!(get_prop(item, "reasoning"), Some(Value::Bool(true)));
    let has_image = input_modalities
        .iter()
        .any(|m| matches!(m, Value::String(s) if s == "image"));
    let kind = if has_image { "imageToText" } else { "llm" };

    // name: `String(item.display_name || item.displayName || item.name ||
    //   id).trim()` — `||` chain, `id` fallback is the UNtrimmed id string.
    let name_source = match first_truthy(item, &["display_name", "displayName", "name"]) {
        Some(v) => js_to_string(v),
        None => id_str.clone(),
    };
    let name_trimmed = js_trim(&name_source).to_string();

    // `{...item}` own enumerable props in JS order, then normalized fields.
    let mut out = Map::new();
    if let Value::Object(o) = item {
        for (k, v) in ordered_entries(o) {
            out.insert(k.clone(), v.clone());
        }
    }
    out.insert("id".into(), Value::String(id_trimmed));
    out.insert("name".into(), Value::String(name_trimmed));
    out.insert("provider".into(), Value::String(upstream_provider.clone()));
    out.insert(
        "upstreamProvider".into(),
        Value::String(upstream_provider.clone()),
    );
    out.insert("reasoning".into(), Value::Bool(reasoning));
    out.insert("inputModalities".into(), Value::Array(input_modalities));
    out.insert("kind".into(), json!(kind));
    out.insert("type".into(), json!(kind));

    let mut caps = Map::new();
    caps.insert("vision".into(), Value::Bool(has_image));
    caps.insert("reasoning".into(), Value::Bool(reasoning));
    if let Some(cl) = context_length {
        caps.insert("contextWindow".into(), js_num(cl));
    }
    if let Some(mo) = max_output_tokens {
        caps.insert("maxOutput".into(), js_num(mo));
    }
    if !upstream_provider.is_empty() {
        caps.insert(
            "upstreamProvider".into(),
            Value::String(upstream_provider.clone()),
        );
    }
    out.insert("capabilities".into(), Value::Object(caps));
    if let Some(cl) = context_length {
        out.insert("contextLength".into(), js_num(cl));
    }
    if let Some(mo) = max_output_tokens {
        out.insert("maxOutputTokens".into(), js_num(mo));
    }
    if upstream_provider == "anthropic" {
        let mut compat = Map::new();
        compat.insert("supportsReasoningEffort".into(), Value::Bool(false));
        compat.insert("cacheControlFormat".into(), json!("anthropic"));
        out.insert("compat".into(), Value::Object(compat));
    }
    Some(Value::Object(out))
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
