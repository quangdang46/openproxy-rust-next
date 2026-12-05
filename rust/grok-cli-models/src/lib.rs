//! Typed API for `open-sse/services/grokCliModels.js`.
//!
//! `parseGrokCliModels` normalizes the Grok CLI model catalog (array form,
//! `{data|models|results}` envelope, or object map keyed by model id) into
//! a list of model objects. The output objects are open-ended: every own
//! enumerable input property is preserved via a JS-order spread, then `id`,
//! `name`, `contextLength?`, `maxOutputTokens?` are normalized/overwritten.
//! The typed API therefore returns `Vec<Value>` (each entry a JSON object)
//! rather than a closed struct — callers read the known fields from the
//! object.
//!
//! JS-only values the typed domain cannot express (wire markers `$utf16`,
//! `$num`, `$map`, …) are out of scope: this API operates on plain
//! `serde_json::Value`. `napi-compat` keeps the mass-bridged scaffold for
//! the JS wrapper until it is retired.

// ---- typed implementation ------------------------------------------------------

use serde_json::{Map, Value};

const GROK_CLI_MODEL: &str = "grok-build";

/// JS `String.prototype.trim` whitespace (incl. U+FEFF, which Rust's
/// `char::is_whitespace` does not cover).
fn is_js_ws(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_ws)
}

fn is_nullish(v: &Value) -> bool {
    v.is_null()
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

/// `String(v)` for the plain-JSON subset (objects/arrays approximate JS).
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
            // ToPrimitive → join(',') → ToNumber.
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
        Value::Object(_) => f64::NAN, // "[object Object]" → NaN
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

/// Canonical JS array-index key → numeric value (`"0"`..`"4294967294"`,
/// no leading zeros). These sort before all other own keys.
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

/// Own enumerable entries in JS `Object.entries`/spread order: canonical
/// integer-index keys ascending first, then remaining keys in insertion
/// order.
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

/// `obj[key]` for plain JSON objects; primitives box to `undefined`.
fn get_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

/// First non-nullish (`??`) of `obj[k1] ?? obj[k2] ?? …`.
fn nullish_prop<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().find_map(|k| get_prop(v, k).filter(|p| !is_nullish(p)))
}

/// `[key, raw]` model entries; `key` is `None` for array-form items.
fn model_entries(data: &Value) -> Vec<(Option<String>, Value)> {
    let empty = Value::Array(Vec::new());
    let value: &Value = if matches!(data, Value::Array(_)) {
        data
    } else {
        // `data?.data ?? data?.models ?? data?.results ?? []`
        // `??` skips only null/undefined — falsy values like 0/"" are taken.
        let mut found: Option<&Value> = None;
        for k in ["data", "models", "results"] {
            if let Some(p) = get_prop(data, k)
                && !is_nullish(p)
            {
                found = Some(p);
                break;
            }
        }
        found.unwrap_or(&empty)
    };

    if let Value::Array(items) = value {
        return items.iter().map(|i| (None, i.clone())).collect();
    }
    if js_truthy(value) && matches!(value, Value::Object(_)) {
        return value
            .as_object()
            .map(|o| {
                ordered_entries(o)
                    .into_iter()
                    .map(|(k, v)| (Some(k.clone()), v.clone()))
                    .collect()
            })
            .unwrap_or_default();
    }
    Vec::new()
}

/// JS number → JSON value: integer-valued f64 emit as integers.
fn js_num(n: f64) -> Value {
    if n.is_finite() && n.fract() == 0.0 && n >= i64::MIN as f64 && n <= i64::MAX as f64 {
        Value::from(n as i64)
    } else {
        serde_json::Number::from_f64(n).map_or(Value::Null, Value::Number)
    }
}

/// `parseGrokCliModels(data)` — normalized model objects in JS key order.
pub fn parse_grok_cli_models(data: &Value) -> Vec<Value> {
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut models: Vec<Value> = Vec::new();

    for (key, raw) in model_entries(data) {
        // `typeof raw === "string" ? { id: raw } : raw`
        let wrapped;
        let item: &Value = if matches!(raw, Value::String(_)) {
            wrapped = {
                let mut m = Map::new();
                m.insert("id".into(), raw.clone());
                Value::Object(m)
            };
            &wrapped
        } else {
            &raw
        };
        // `!item || typeof item !== "object" || Array.isArray(item)` → skip
        if !matches!(item, Value::Object(_)) {
            continue;
        }

        // `String(item.id ?? item.model_id ?? item.modelId ?? item.model ??
        //   item.slug ?? key ?? item.name ?? "").trim()`
        let id_raw: Option<Value> = nullish_prop(
            item,
            &["id", "model_id", "modelId", "model", "slug"],
        )
        .cloned()
        .or_else(|| key.as_ref().map(|k| Value::String(k.clone())))
        .or_else(|| nullish_prop(item, &["name"]).cloned());
        let empty = Value::String(String::new());
        let id = js_trim(&js_to_string(id_raw.as_ref().unwrap_or(&empty))).to_string();
        if id.is_empty() || !seen.insert(id.clone()) {
            continue;
        }

        // `name: item.display_name ?? item.displayName ?? item.name ?? id`
        // (raw value, no coercion; `id` fallback is the trimmed id string).
        let name_val = nullish_prop(item, &["display_name", "displayName", "name"])
            .cloned()
            .unwrap_or_else(|| Value::String(id.clone()));

        // `{...item}` own enumerable props in JS order, then id/name.
        let mut model = Map::new();
        if let Some(o) = item.as_object() {
            for (k, v) in ordered_entries(o) {
                model.insert(k.clone(), v.clone());
            }
        }
        model.insert("id".into(), Value::String(id.clone()));
        model.insert("name".into(), name_val);

        let context_length = nullish_prop(
            item,
            &[
                "context_length",
                "contextLength",
                "context_window",
                "contextWindow",
            ],
        )
        .map(js_to_number)
        .unwrap_or(f64::NAN);
        if context_length.is_finite() && context_length > 0.0 {
            model.insert("contextLength".into(), js_num(context_length));
        }
        let max_output = nullish_prop(item, &["max_output_tokens", "maxOutputTokens"])
            .map(js_to_number)
            .unwrap_or(f64::NAN);
        if max_output.is_finite() && max_output > 0.0 {
            model.insert("maxOutputTokens".into(), js_num(max_output));
        }

        if id == GROK_CLI_MODEL {
            // `model.contextLength ||= 500000` / `||= 64000` — assign when the
            // current value is JS-falsy (absent, 0, "", false, NaN, null).
            if !model.get("contextLength").is_some_and(js_truthy) {
                model.insert("contextLength".into(), js_num(500000.0));
            }
            if !model.get("maxOutputTokens").is_some_and(js_truthy) {
                model.insert("maxOutputTokens".into(), js_num(64000.0));
            }
        }

        models.push(Value::Object(model));
    }

    models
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
