//! Port of `open-sse/services/kimchiModels.js` (sync pure exports).
//!
//! `normalizeKimchiModel` + `buildKimchiModelsUrl` are ported; the catalog
//! cache, `rememberModels`/`metadataByModelId` store, `readToken`/`cacheKey`
//! (sha256), `fetchKimchiCatalogRaw`, `resolveKimchiModels`,
//! `getCachedKimchiModelMetadata`, `clearKimchiCatalog` stay JS-side.

use serde_json::{Map, Value, json};

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

/// JS `typeof` for the marker-carrying wire values this module inspects.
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

/// JS truthiness for wire values (marker-aware).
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

const JS_WS_UNITS: &[u16] = &[
    0x20, 0x09, 0x0a, 0x0d, 0x0b, 0x0c, 0xa0, 0x1680, 0x2000, 0x2001, 0x2002, 0x2003, 0x2004,
    0x2005, 0x2006, 0x2007, 0x2008, 0x2009, 0x200a, 0x2028, 0x2029, 0x202f, 0x205f, 0x3000, 0xfeff,
];

/// `String.prototype.trim` on UTF-16 units.
/// UTF-16-unit equality against an ASCII literal.
fn units_is(u: &[u16], s: &str) -> bool {
    u.len() == s.len() && u.iter().copied().eq(s.encode_utf16())
}

fn trim_units(units: &[u16]) -> &[u16] {
    let is_ws = |u: &u16| JS_WS_UNITS.contains(u);
    let start = units.iter().position(|u| !is_ws(u)).unwrap_or(units.len());
    let end = units
        .iter()
        .rposition(|u| !is_ws(u))
        .map(|i| i + 1)
        .unwrap_or(start);
    &units[start..end.max(start)]
}

/// `obj[key]` — V8 null/undefined read errors; primitives box to undefined.
fn get_prop<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    if v.is_null() {
        return Err(format!(
            "TypeError: Cannot read properties of null (reading '{key}')"
        ));
    }
    if is_undef(v) {
        return Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{key}')"
        ));
    }
    Ok(match v {
        Value::Object(o) => {
            // Marker objects stand in for JS primitives/classes: their own
            // props are what JS sees ($utf16 string has no named props, a Map
            // has none either — all miss).
            o.get(key)
        }
        _ => None,
    })
}

/// First truthy of `obj[k1] || obj[k2] || …`.
fn first_truthy<'a>(v: &'a Value, keys: &[&str]) -> Result<Option<&'a Value>, String> {
    for k in keys {
        if let Some(p) = get_prop(v, k)?
            && js_truthy(p)
        {
            return Ok(Some(p));
        }
    }
    Ok(None)
}

// ---- String()/Number() coercions -------------------------------------------

/// `String(v)` — enough fidelity for model metadata fields.
fn js_to_string(v: &Value) -> String {
    match js_typeof(v) {
        "undefined" => "undefined".into(),
        "object" => {
            if v.is_null() {
                "null".into()
            } else if let Some(units) = js_bridge::js::string_units(v) {
                String::from_utf16_lossy(&units)
            } else if marker(v, "$date").is_some() {
                "Invalid Date".into()
            } else if marker(v, "$map").is_some() {
                "[object Map]".into()
            } else if marker(v, "$set").is_some() {
                "[object Set]".into()
            } else if marker(v, "$bigint").is_some() {
                marker(v, "$bigint")
                    .and_then(|b| b.as_str())
                    .unwrap_or_default()
                    .to_string()
            } else if marker(v, "$bytes").is_some() || marker(v, "$buffer").is_some() {
                // Uint8Array/Buffer toString → comma-joined bytes.
                let bytes = marker(v, "$bytes")
                    .or_else(|| marker(v, "$buffer"))
                    .and_then(|b| b.as_array())
                    .cloned()
                    .unwrap_or_default();
                bytes
                    .iter()
                    .map(|b| {
                        js_bridge::js::as_number(b)
                            .map(|n| js_to_uint8(n).to_string())
                            .unwrap_or_default()
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            } else {
                match v {
                    Value::Array(items) => items
                        .iter()
                        .map(|x| {
                            if is_undef(x) || x.is_null() {
                                String::new()
                            } else {
                                js_to_string(x)
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(","),
                    Value::Object(_) => "[object Object]".into(),
                    _ => unreachable!(),
                }
            }
        }
        "number" => js_bridge::js::number_to_string(js_bridge::js::as_number(v).unwrap_or(f64::NAN)),
        "boolean" => matches!(v, Value::Bool(true)).to_string(),
        "string" => String::from_utf16_lossy(&js_bridge::js::string_units(v).unwrap_or_default()),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .unwrap_or_default()
            .to_string(),
        _ => unreachable!(),
    }
}

fn js_to_uint8(n: f64) -> u8 {
    if !n.is_finite() {
        return 0;
    }
    n.trunc().rem_euclid(256.0) as u8
}

/// `ToNumber` for the JSON-representable subset.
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
                // ToNumber(object) → ToPrimitive → toString. Arrays join with
                // ',' (null/undefined → ""); plain objects → "[object Object]".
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
        "bigint" => f64::NAN, // Number(bigint) actually works in JS! see below
        _ => f64::NAN,
    }
}

/// `Number(v)` — JS allows Number(bigint); wire bigints parse like numbers.
fn js_number_coerce(v: &Value) -> f64 {
    if let Some(s) = marker(v, "$bigint").and_then(|b| b.as_str()) {
        return s.parse::<f64>().unwrap_or(f64::NAN);
    }
    js_to_number(v)
}

/// JS `ToNumber(string)`: whole trimmed string must be a valid literal.
fn js_str_to_number(s: &str) -> f64 {
    let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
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
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut int_digits = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
        int_digits += 1;
    }
    let mut frac_digits = 0;
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
            frac_digits += 1;
        }
    }
    if int_digits == 0 && frac_digits == 0 {
        return false;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        i += 1;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            i += 1;
        }
        let exp_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == exp_start {
            return false;
        }
    }
    i == bytes.len()
}

// ---- exports ----------------------------------------------------------------

const KIMCHI_API: &str = "https://llm.kimchi.dev";

/// `normalizeKimchiEndpoint` + `buildKimchiModelsUrl` — operates on UTF-16
/// units so lone surrogates survive exactly (JS strings are UTF-16).
pub fn build_kimchi_models_url(endpoint: Value) -> Result<Value, String> {
    // `typeof endpoint === "string" ? endpoint.trim() : ""`
    let mut units: Vec<u16> = match js_typeof(&endpoint) {
        "string" => js_bridge::js::string_units(&endpoint).unwrap_or_default(),
        _ => Vec::new(),
    };
    // .trim() then `(raw || KIMCHI_API)` — empty → default.
    units = trim_units(&units).to_vec();
    if units.is_empty() {
        units = KIMCHI_API.encode_utf16().collect();
    }
    // .replace(/\/+$/, "") — strip trailing '/' units.
    while units.last() == Some(&0x2f) {
        units.pop();
    }
    let mut out = units;
    out.extend("/v1/models/metadata?include_in_cli=true".encode_utf16());
    Ok(js_bridge::js::utf16_string(&out))
}

/// `normalizeKimchiModel(item)`.
pub fn normalize_kimchi_model(item: Value) -> Result<Value, String> {
    // `!item || typeof item !== "object"` → null. Marker-aware typeof.
    if js_typeof(&item) != "object" || item.is_null() {
        return Ok(Value::Null);
    }
    // `item.slug || item.id || item.model || item.name`
    let id_val = first_truthy(&item, &["slug", "id", "model", "name"])?;
    let id_units = match id_val {
        Some(v) if js_bridge::js::string_units(v).is_some() => js_bridge::js::string_units(v).unwrap(),
        _ => return Ok(Value::Null), // falsy chain or non-string id
    };
    let id_trimmed = trim_units(&id_units);
    if id_trimmed.is_empty() {
        return Ok(Value::Null);
    }

    // input_modalities: filter to exact "text"/"image" strings.
    let input_modalities: Vec<Value> = match get_prop(&item, "input_modalities")? {
        Some(Value::Array(items)) => items
            .iter()
            .filter(|v| {
                js_bridge::js::string_units(v)
                    .is_some_and(|u| units_is(&u, "text") || units_is(&u, "image"))
            })
            .map(|v| {
                let u = js_bridge::js::string_units(v).unwrap();
                js_bridge::js::utf16_string(&u)
            })
            .collect(),
        _ => Vec::new(),
    };

    // `item.limits && typeof item.limits === "object"` — non-object/absent
    // limits behave like `{}` (every prop read misses).
    let limits_null = Value::Null;
    let limits: &Value = match get_prop(&item, "limits")? {
        Some(l) if js_truthy(l) && js_typeof(l) == "object" => l,
        _ => &limits_null,
    };

    // `Number(limits.context_window || item.contextLength || item.context_length) || undefined`
    let context_length = coerce_number_chain(&[
        get_prop(limits, "context_window").ok().flatten(),
        get_prop(&item, "contextLength").ok().flatten(),
        get_prop(&item, "context_length").ok().flatten(),
    ]);
    let max_output_tokens = coerce_number_chain(&[
        get_prop(limits, "max_output_tokens").ok().flatten(),
        get_prop(&item, "maxOutputTokens").ok().flatten(),
        get_prop(&item, "max_output_tokens").ok().flatten(),
    ]);

    let upstream_provider_units = match get_prop(&item, "provider")? {
        Some(p) if js_bridge::js::string_units(p).is_some() => js_bridge::js::string_units(p).unwrap(),
        _ => Vec::new(),
    };
    let upstream_provider = String::from_utf16_lossy(&upstream_provider_units);
    let reasoning = matches!(get_prop(&item, "reasoning")?, Some(Value::Bool(true)));
    let has_image = input_modalities
        .iter()
        .any(|m| js_bridge::js::string_units(m).is_some_and(|u| units_is(&u, "image")));
    let kind = if has_image { "imageToText" } else { "llm" };

    // name: `String(item.display_name || item.displayName || item.name || id).trim()`
    // — the `|| id` fallback uses the UNtrimmed id string.
    let name_source = match first_truthy(&item, &["display_name", "displayName", "name"])? {
        Some(v) => js_string_value(v),
        None => id_units.clone(),
    };
    let name_trimmed = trim_units(&name_source);

    // `{...item, id, name, provider, upstreamProvider, reasoning,
    //   inputModalities, kind, type, capabilities, [contextLength],
    //   [maxOutputTokens]}` then optional `compat`.
    let mut out = spread_item(&item)?;
    js_set(&mut out, "id", js_bridge::js::utf16_string(id_trimmed));
    js_set(&mut out, "name", js_bridge::js::utf16_string(name_trimmed));
    js_set(
        &mut out,
        "provider",
        js_bridge::js::utf16_string(&upstream_provider_units),
    );
    js_set(
        &mut out,
        "upstreamProvider",
        js_bridge::js::utf16_string(&upstream_provider_units),
    );
    js_set(&mut out, "reasoning", Value::Bool(reasoning));
    js_set(
        &mut out,
        "inputModalities",
        Value::Array(input_modalities.clone()),
    );
    js_set(&mut out, "kind", json!(kind));
    js_set(&mut out, "type", json!(kind));

    let mut caps = Map::new();
    caps.insert("vision".into(), Value::Bool(has_image));
    caps.insert("reasoning".into(), Value::Bool(reasoning));
    if let Some(cl) = context_length {
        caps.insert("contextWindow".into(), js_bridge::js::number(cl));
    }
    if let Some(mo) = max_output_tokens {
        caps.insert("maxOutput".into(), js_bridge::js::number(mo));
    }
    if !upstream_provider_units.is_empty() {
        caps.insert(
            "upstreamProvider".into(),
            js_bridge::js::utf16_string(&upstream_provider_units),
        );
    }
    js_set(&mut out, "capabilities", Value::Object(caps));
    if let Some(cl) = context_length {
        js_set(&mut out, "contextLength", js_bridge::js::number(cl));
    }
    if let Some(mo) = max_output_tokens {
        js_set(&mut out, "maxOutputTokens", js_bridge::js::number(mo));
    }
    if upstream_provider == "anthropic" {
        let mut compat = Map::new();
        compat.insert("supportsReasoningEffort".into(), Value::Bool(false));
        compat.insert("cacheControlFormat".into(), json!("anthropic"));
        js_set(&mut out, "compat", Value::Object(compat));
    }
    Ok(Value::Object(out))
}

/// `Number(limits.a || item.b || item.c) || undefined` — first JS-truthy
/// candidate, `Number()` coerced; falsy numeric result → undefined.
fn coerce_number_chain(candidates: &[Option<&Value>]) -> Option<f64> {
    let v = candidates.iter().flatten().find(|v| js_truthy(v))?;
    let n = js_number_coerce(v);
    (n != 0.0 && !n.is_nan()).then_some(n)
}

/// `String(v)` as UTF-16 units (keeps lone surrogates exact).
fn js_string_value(v: &Value) -> Vec<u16> {
    match js_typeof(v) {
        "string" => js_bridge::js::string_units(v).unwrap_or_default(),
        "number" => js_bridge::js::number_to_string(js_bridge::js::as_number(v).unwrap_or(f64::NAN))
            .encode_utf16()
            .collect(),
        "boolean" => {
            if matches!(v, Value::Bool(true)) {
                vec![b't' as u16, b'r' as u16, b'u' as u16, b'e' as u16]
            } else {
                vec![
                    b'f' as u16,
                    b'a' as u16,
                    b'l' as u16,
                    b's' as u16,
                    b'e' as u16,
                ]
            }
        }
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .unwrap_or_default()
            .encode_utf16()
            .collect(),
        "undefined" => "undefined".encode_utf16().collect(),
        _ => {
            // null / object / array → String() text, then units.
            js_to_string(v).encode_utf16().collect()
        }
    }
}

/// `{...item}` own enumerable props (plain objects only reach here —
/// non-objects returned null earlier; arrays/markers have no named props
/// that survive the id chain, but handle them faithfully anyway).
fn spread_item(item: &Value) -> Result<Map<String, Value>, String> {
    let mut out = Map::new();
    match item {
        Value::Object(o) if !is_marker_keyed(o) => {
            for (k, v) in o {
                out.insert(k.clone(), v.clone());
            }
        }
        Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                out.insert(i.to_string(), v.clone());
            }
        }
        Value::Object(_) => {
            // $bytes/$buffer → Uint8Array/Buffer index props.
            for key in ["$bytes", "$buffer"] {
                if let Some(arr) = marker(item, key).and_then(|m| m.as_array()) {
                    for (i, v) in arr.iter().enumerate() {
                        out.insert(i.to_string(), v.clone());
                    }
                }
            }
        }
        _ => {}
    }
    Ok(out)
}

fn is_marker_keyed(o: &Map<String, Value>) -> bool {
    o.len() == 1
        && o.keys().next().is_some_and(|k| {
            matches!(
                k.as_str(),
                "$undefined"
                    | "$utf16"
                    | "$num"
                    | "$bigint"
                    | "$date"
                    | "$bytes"
                    | "$buffer"
                    | "$map"
                    | "$set"
                    | "$aliasproto"
            )
        })
}

/// `obj[key] = value` preserving JS insertion order (overwrite in place).
fn js_set(out: &mut Map<String, Value>, key: &str, value: Value) {
    out.insert(key.to_string(), value);
}
