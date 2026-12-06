//! Port of `open-sse/services/nous.js` — the five pure exports.
//!
//! Constants (`NOUS_*` URLs, `NOUS_VALIDATION_MODEL`, …) stay JS-side; the
//! probe body embeds the same literals the source interpolates.

use serde_json::{Map, Value, json};

// ---- shared JS-semantics helpers (same conventions as sibling crates) ---------

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => {
            if js_bridge::js::string_units(v).is_some() {
                "string"
            } else if js_bridge::js::as_number(v).is_some() {
                "number"
            } else if marker(v, "$bigint").is_some() {
                "bigint"
            } else if marker(v, "$undefined").is_some() {
                "undefined"
            } else {
                "object"
            }
        }
    }
}

fn js_truthy(v: &Value) -> bool {
    if is_undef(v) {
        return false;
    }
    match js_typeof(v) {
        "undefined" => false,
        "object" => !v.is_null(),
        "boolean" => matches!(v, Value::Bool(true)),
        "number" => js_bridge::js::as_number(v).is_some_and(|n| n != 0.0 && !n.is_nan()),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .is_some_and(|s| s != "0"),
        "string" => js_bridge::js::string_units(v).is_some_and(|u| !u.is_empty()),
        _ => false,
    }
}

fn is_nullish(v: &Value) -> bool {
    v.is_null() || is_undef(v)
}

/// `obj.key` read that never throws: nullish/primitive → miss.
fn safe_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

/// `String(v)` / template `${v}` preserving UTF-16 units (lone surrogates).
fn js_to_string_units(v: &Value) -> Option<Vec<u16>> {
    match js_typeof(v) {
        "undefined" => Some("undefined".encode_utf16().collect()),
        "object" => {
            if v.is_null() {
                Some("null".encode_utf16().collect())
            } else if let Some(units) = js_bridge::js::string_units(v) {
                Some(units)
            } else if marker(v, "$date").is_some() {
                // Date#toString is locale/TZ dependent; only ever feeds
                // concat paths here, where the exact text is unrecoverable.
                Some("Invalid Date".encode_utf16().collect())
            } else if marker(v, "$map").is_some() {
                Some("[object Map]".encode_utf16().collect())
            } else if marker(v, "$set").is_some() {
                Some("[object Set]".encode_utf16().collect())
            } else if marker(v, "$bigint").is_some() {
                marker(v, "$bigint")
                    .and_then(|b| b.as_str())
                    .map(|s| s.encode_utf16().collect())
            } else if let Some(buf) = marker(v, "$buffer") {
                // Buffer#toString() is UTF-8 decode (with U+FFFD on invalid
                // sequences), unlike Uint8Array's join(",").
                let bytes = buf
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|b| {
                                js_bridge::js::as_number(b)
                                    .map(|n| {
                                        if !n.is_finite() {
                                            0u8
                                        } else {
                                            n.trunc().rem_euclid(256.0) as u8
                                        }
                                    })
                                    .unwrap_or(0)
                            })
                            .collect::<Vec<u8>>()
                    })
                    .unwrap_or_default();
                Some(String::from_utf8_lossy(&bytes).encode_utf16().collect())
            } else if marker(v, "$bytes").is_some() {
                let bytes = marker(v, "$bytes")
                    .and_then(|b| b.as_array())
                    .cloned()
                    .unwrap_or_default();
                Some(
                    bytes
                        .iter()
                        .map(|b| {
                            js_bridge::js::as_number(b)
                                .map(|n| {
                                    if !n.is_finite() {
                                        0u8
                                    } else {
                                        n.trunc().rem_euclid(256.0) as u8
                                    }
                                })
                                .unwrap_or(0)
                                .to_string()
                        })
                        .collect::<Vec<_>>()
                        .join(",")
                        .encode_utf16()
                        .collect(),
                )
            } else {
                match v {
                    Value::Array(items) => {
                        // Array#toString = join(",") — null/undefined → "".
                        let mut out = String::new();
                        for (i, x) in items.iter().enumerate() {
                            if i > 0 {
                                out.push(',');
                            }
                            if !is_nullish(x) {
                                out.push_str(
                                    &js_to_string_units(x)
                                        .map(|u| String::from_utf16_lossy(&u))
                                        .unwrap_or_default(),
                                );
                            }
                        }
                        Some(out.encode_utf16().collect())
                    }
                    Value::Object(_) => Some("[object Object]".encode_utf16().collect()),
                    _ => None,
                }
            }
        }
        "number" => Some(
            js_bridge::js::number_to_string(js_bridge::js::as_number(v).unwrap_or(f64::NAN))
                .encode_utf16()
                .collect(),
        ),
        "boolean" => Some(
            if matches!(v, Value::Bool(true)) {
                "true"
            } else {
                "false"
            }
            .encode_utf16()
            .collect(),
        ),
        "string" => Some(js_bridge::js::string_units(v).unwrap_or_default()),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .map(|s| s.encode_utf16().collect()),
        _ => None,
    }
}

fn js_to_string(v: &Value) -> String {
    js_to_string_units(v)
        .map(|u| String::from_utf16_lossy(&u))
        .unwrap_or_default()
}

fn js_to_number(v: &Value) -> f64 {
    match js_typeof(v) {
        "undefined" => f64::NAN,
        "object" => {
            if v.is_null() {
                0.0
            } else if let Some(n) = js_bridge::js::as_number(v) {
                n
            } else if let Some(units) = js_bridge::js::string_units(v) {
                js_str_to_number(&String::from_utf16_lossy(&units))
            } else {
                js_str_to_number(&js_to_string(v))
            }
        }
        "number" => js_bridge::js::as_number(v).unwrap_or(f64::NAN),
        "boolean" => {
            if matches!(v, Value::Bool(true)) {
                1.0
            } else {
                0.0
            }
        }
        "string" => js_str_to_number(&String::from_utf16_lossy(
            &js_bridge::js::string_units(v).unwrap_or_default(),
        )),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

/// JS `ToNumber(string)`: whole trimmed string must be a valid literal.
fn js_str_to_number(s: &str) -> f64 {
    const JS_WS: &[u16] = &[
        0x20, 0x09, 0x0a, 0x0d, 0x0b, 0x0c, 0xa0, 0x1680, 0x2000, 0x2001, 0x2002, 0x2003, 0x2004,
        0x2005, 0x2006, 0x2007, 0x2008, 0x2009, 0x200a, 0x2028, 0x2029, 0x202f, 0x205f, 0x3000,
        0xfeff,
    ];
    let units: Vec<u16> = s.encode_utf16().collect();
    let is_ws = |u: u16| JS_WS.contains(&u);
    let start = units.iter().position(|u| !is_ws(*u)).unwrap_or(units.len());
    let end = units
        .iter()
        .rposition(|u| !is_ws(*u))
        .map(|i| i + 1)
        .unwrap_or(start);
    let t = String::from_utf16_lossy(&units[start..end.max(start)]);
    if t.is_empty() {
        return 0.0;
    }
    if t == "Infinity" || t == "+Infinity" {
        return f64::INFINITY;
    }
    if t == "-Infinity" {
        return f64::NEG_INFINITY;
    }
    for (prefix, radix) in [
        ("0x", 16),
        ("0X", 16),
        ("0b", 2),
        ("0B", 2),
        ("0o", 8),
        ("0O", 8),
    ] {
        if let Some(h) = t.strip_prefix(prefix) {
            if !h.is_empty() && h.chars().all(|c| c.is_digit(radix)) {
                return u128::from_str_radix(h, radix)
                    .map(|n| n as f64)
                    .unwrap_or(f64::NAN);
            }
            return f64::NAN;
        }
    }
    if is_js_decimal_literal(&t) {
        t.parse::<f64>().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// JS decimal literal grammar for ToNumber: optional sign, digits with
/// optional fraction and exponent — the entire string must match.
fn is_js_decimal_literal(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let mut digits = false;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        digits = true;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            digits = true;
        }
    }
    if !digits {
        return false;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return false;
        }
    }
    i == b.len()
}

// ---- String.prototype.trim on UTF-16 units ------------------------------------

const JS_WS_UNITS: &[u16] = &[
    0x20, 0x09, 0x0a, 0x0d, 0x0b, 0x0c, 0xa0, 0x1680, 0x2000, 0x2001, 0x2002, 0x2003, 0x2004,
    0x2005, 0x2006, 0x2007, 0x2008, 0x2009, 0x200a, 0x2028, 0x2029, 0x202f, 0x205f, 0x3000, 0xfeff,
];

fn trim_units(units: &[u16]) -> Vec<u16> {
    let is_ws = |u: u16| JS_WS_UNITS.contains(&u);
    let start = units.iter().position(|u| !is_ws(*u)).unwrap_or(units.len());
    let end = units
        .iter()
        .rposition(|u| !is_ws(*u))
        .map(|i| i + 1)
        .unwrap_or(start);
    units[start..end.max(start)].to_vec()
}

// ---- shared model helpers ------------------------------------------------------

/// `getRawModels(payload)` → element refs, or empty.
fn raw_models(payload: &Value) -> Vec<&Value> {
    if let Value::Array(a) = payload {
        return a.iter().collect();
    }
    // `payload?.data || payload?.models || payload?.results || []` — first
    // truthy wins; primitives/markers read as undefined via safe_prop.
    let mut models = None;
    for key in ["data", "models", "results"] {
        if let Some(v) = safe_prop(payload, key)
            && js_truthy(v)
        {
            models = Some(v);
            break;
        }
    }
    match models {
        Some(Value::Array(a)) => a.iter().collect(),
        _ => Vec::new(),
    }
}

/// `isTextCapable(model)` — `!Array.isArray(om) || om.length===0 || om.includes("text")`.
fn is_text_capable(model: &Value) -> bool {
    let om = safe_prop(model, "architecture").and_then(|a| safe_prop(a, "output_modalities"));
    match om {
        Some(Value::Array(a)) => {
            a.is_empty()
                || a.iter().any(|x| {
                    js_bridge::js::string_units(x).is_some_and(|u| {
                        u.len() == 4 && u.iter().zip(b"text").all(|(a, b)| *a == *b as u16)
                    })
                })
        }
        _ => true,
    }
}

/// `asPositiveInteger(v)` — `Number(v)` must be a positive integer.
fn as_positive_integer(v: Option<&Value>) -> Option<f64> {
    let n = match v {
        Some(x) => js_to_number(x),
        None => f64::NAN,
    };
    (n.is_finite() && n.fract() == 0.0 && n > 0.0).then_some(n)
}

/// `model.context_length ?? model.top_provider?.context_length`.
fn context_length_raw(m: &Value) -> Option<&Value> {
    match safe_prop(m, "context_length") {
        Some(v) if !is_nullish(v) => Some(v),
        _ => safe_prop(m, "top_provider").and_then(|t| safe_prop(t, "context_length")),
    }
}

/// `model.top_provider?.max_completion_tokens`.
fn max_output_raw(m: &Value) -> Option<&Value> {
    safe_prop(m, "top_provider").and_then(|t| safe_prop(t, "max_completion_tokens"))
}

/// One `normalizeNousModels` map step → normalized object or None (JS `null`).
fn normalize_one(model: &Value) -> Option<Value> {
    // `typeof model?.id === "string" ? model.id.trim() : ""`
    let id_val = safe_prop(model, "id").filter(|v| js_typeof(v) == "string");
    let units = id_val.and_then(js_bridge::js::string_units)?;
    let trimmed = trim_units(&units);
    if trimmed.is_empty() {
        return None;
    }
    let id = js_bridge::js::utf16_string(&trimmed);

    let mut out = Map::new();
    out.insert("id".into(), id.clone());
    // `name: model.name || id` — truthy raw value passes through as-is.
    let name = match safe_prop(model, "name") {
        Some(v) if js_truthy(v) => v.clone(),
        _ => id,
    };
    out.insert("name".into(), name);
    if let Some(n) = as_positive_integer(context_length_raw(model)) {
        out.insert("contextLength".into(), js_bridge::js::number(n));
    }
    if let Some(n) = as_positive_integer(max_output_raw(model)) {
        out.insert("maxOutputTokens".into(), js_bridge::js::number(n));
    }
    if let Some(d) = safe_prop(model, "description")
        && js_truthy(d)
    {
        out.insert("description".into(), d.clone());
    }
    Some(Value::Object(out))
}

/// `"nousresearch/"` prefix check on UTF-16 units (`String#startsWith`).
fn starts_with_nous_prefix(id: &Value) -> bool {
    const PREFIX: &[u8] = b"nousresearch/";
    let Some(u) = js_bridge::js::string_units(id) else {
        return false;
    };
    u.len() >= PREFIX.len()
        && u[..PREFIX.len()]
            .iter()
            .zip(PREFIX.iter())
            .all(|(a, b)| *a == *b as u16)
}

/// Shared body of `normalizeNousModels`: filter → map → filter(Boolean) →
/// stable `nousresearch/`-first sort.
fn normalize_models_list(items: Vec<&Value>) -> Vec<Value> {
    let mut out: Vec<Value> = items
        .into_iter()
        .filter(|m| is_text_capable(m))
        .filter_map(normalize_one)
        .collect();
    let group = |v: &Value| -> f64 {
        if safe_prop(v, "id").is_some_and(starts_with_nous_prefix) {
            0.0
        } else {
            1.0
        }
    };
    js_bridge::js::sort(&mut out, |a, b| group(a) - group(b));
    out
}

/// `isZeroPrice(v)` — `v !== null && v !== undefined && Number(v) === 0`.
fn is_zero_price(v: Option<&Value>) -> bool {
    let Some(x) = v else { return false };
    !x.is_null() && !is_undef(x) && js_to_number(x) == 0.0
}

// ---- exports ------------------------------------------------------------------

const CHAT_COMPLETIONS_URL: &str = "https://inference-api.nousresearch.com/v1/chat/completions";
// `JSON.stringify` of the probe request body, keys in source order.
const PROBE_BODY: &str = "{\"model\":\"poolside/laguna-xs-2.1:free\",\"messages\":[{\"role\":\"user\",\"content\":\"ping\"}],\"max_tokens\":1,\"stream\":false}";

/// `normalizeNousModels(payload)`.
pub fn normalize_nous_models(payload: Value) -> Result<Value, String> {
    Ok(Value::Array(normalize_models_list(raw_models(&payload))))
}

/// `normalizeNousFreeModels(payload)`.
pub fn normalize_nous_free_models(payload: Value) -> Result<Value, String> {
    let free: Vec<&Value> = raw_models(&payload)
        .into_iter()
        .filter(|m| {
            let pricing = safe_prop(m, "pricing");
            is_text_capable(m)
                && is_zero_price(pricing.and_then(|p| safe_prop(p, "prompt")))
                && is_zero_price(pricing.and_then(|p| safe_prop(p, "completion")))
                && as_positive_integer(context_length_raw(m)).is_some_and(|n| n >= 200000.0)
        })
        .collect();
    let mut out = normalize_models_list(free);
    // `.sort((a, b) => (b.contextLength || 0) - (a.contextLength || 0))`
    let cl = |v: &Value| -> f64 {
        safe_prop(v, "contextLength")
            .and_then(js_bridge::js::as_number)
            .unwrap_or(0.0)
    };
    js_bridge::js::sort(&mut out, |a, b| cl(b) - cl(a));
    Ok(Value::Array(out))
}

/// `createNousApiKeyProbe(apiKey)` — `Bearer ${apiKey}` uses JS ToString.
pub fn create_nous_api_key_probe(api_key: Value) -> Result<Value, String> {
    let mut auth = "Bearer ".encode_utf16().collect::<Vec<u16>>();
    auth.extend(js_to_string_units(&api_key).unwrap_or_default());
    let mut headers = Map::new();
    headers.insert("Authorization".into(), js_bridge::js::utf16_string(&auth));
    headers.insert("Content-Type".into(), json!("application/json"));
    let mut options = Map::new();
    options.insert("method".into(), json!("POST"));
    options.insert("headers".into(), Value::Object(headers));
    options.insert("body".into(), json!(PROBE_BODY));
    let mut out = Map::new();
    out.insert("url".into(), json!(CHAT_COMPLETIONS_URL));
    out.insert("options".into(), Value::Object(options));
    Ok(Value::Object(out))
}

/// `isNousApiKeyAccepted(status)` — `status >= 200 && status < 300` via ToNumber.
pub fn is_nous_api_key_accepted(status: Value) -> Result<Value, String> {
    let n = js_to_number(&status);
    Ok(json!((200.0..300.0).contains(&n)))
}

/// `getNousApiKeyValidationError(status)`.
pub fn get_nous_api_key_validation_error(status: Value) -> Result<Value, String> {
    // `status === 401 || status === 403` — strict, numbers only.
    if matches!(js_bridge::js::as_number(&status), Some(n) if n == 401.0 || n == 403.0) {
        return Ok(json!("Invalid or inactive API key"));
    }
    let mut units = "Unable to verify API key (Nous returned "
        .encode_utf16()
        .collect::<Vec<u16>>();
    units.extend(js_to_string_units(&status).unwrap_or_default());
    units.extend(")".encode_utf16());
    Ok(js_bridge::js::utf16_string(&units))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_body_is_stable() {
        let out = create_nous_api_key_probe(json!("k")).unwrap();
        assert_eq!(
            out.pointer("/options/body").unwrap().as_str().unwrap(),
            PROBE_BODY
        );
    }

    #[test]
    fn status_bounds() {
        assert_eq!(is_nous_api_key_accepted(json!(200)).unwrap(), json!(true));
        assert_eq!(is_nous_api_key_accepted(json!("2e2")).unwrap(), json!(true));
        assert_eq!(
            is_nous_api_key_accepted(json!("0x12C")).unwrap(),
            json!(false)
        );
    }

    #[test]
    fn trims_and_sorts() {
        let out = normalize_nous_models(json!([
            {"id": "z", "context_length": 1},
            {"id": "  nousresearch/a  "},
            {"id": "b", "name": 7}
        ]))
        .unwrap();
        let arr = out.as_array().unwrap();
        assert_eq!(arr[0]["id"], json!("nousresearch/a"));
        assert_eq!(arr[1]["id"], json!("z"));
        assert_eq!(arr[2]["name"], json!(7));
    }
}
