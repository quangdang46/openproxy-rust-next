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

// ---- exports ----------------------------------------------------------------

const GROK_CLI_MODEL: &str = "grok-build";

/// JS `null` or `undefined` (wire marker) — the `??` skip condition.
fn is_nullish(v: &Value) -> bool {
    v.is_null() || is_undef(v)
}

/// `obj?.key` — optional-chain read: never throws; primitives and marker
/// stand-ins for non-plain objects miss (JS boxed-property reads → undefined).
fn safe_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

/// Canonical JS array-index key → its numeric value (`"0"`..`"4294967294"`,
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
/// integer-index keys ascending first, then remaining keys in insertion order.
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

/// `Object.entries(v)` for the object shapes that reach it: plain objects
/// (JS key order) and Uint8Array/Buffer markers (index entries). Maps, Sets,
/// Dates and Object.prototype have no own enumerable props → `[]`.
fn js_object_entries(v: &Value) -> Vec<(String, Value)> {
    match v {
        Value::Object(o) if !is_marker_keyed(o) => ordered_entries(o)
            .into_iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
        Value::Object(_) => ["$bytes", "$buffer"]
            .iter()
            .find_map(|key| marker(v, key).and_then(|m| m.as_array()))
            .map(|arr| {
                arr.iter()
                    .enumerate()
                    .map(|(i, b)| (i.to_string(), b.clone()))
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// `{...item}` own enumerable props in JS order.
fn spread_js_ordered(item: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    for (k, v) in js_object_entries(item) {
        out.insert(k, v);
    }
    out
}

/// `modelEntries(data)` — `[key, raw]` pairs; `key` is `null` for the
/// top-level-array form.
fn model_entries(data: &Value) -> Result<Vec<(Option<String>, Value)>, String> {
    // `Array.isArray(data) ? data : data?.data ?? data?.models ?? data?.results ?? []`
    let empty_arr = Value::Array(Vec::new());
    let value: &Value = if matches!(data, Value::Array(_)) {
        data
    } else {
        let mut found: Option<&Value> = None;
        for k in ["data", "models", "results"] {
            if let Some(p) = safe_prop(data, k)
                && !is_nullish(p)
            {
                found = Some(p);
                break;
            }
        }
        found.unwrap_or(&empty_arr)
    };

    if let Value::Array(items) = value {
        return Ok(items.iter().map(|i| (None, i.clone())).collect());
    }
    if js_truthy(value) && js_typeof(value) == "object" {
        return Ok(js_object_entries(value)
            .into_iter()
            .map(|(k, v)| (Some(k), v))
            .collect());
    }
    Ok(Vec::new())
}

/// First non-nullish of `obj[k1] ?? obj[k2] ?? …` (plain `.` reads — the
/// receiver is always a verified object here).
fn nullish_prop<'a>(v: &'a Value, keys: &[&str]) -> Result<Option<&'a Value>, String> {
    for k in keys {
        if let Some(p) = get_prop(v, k)?
            && !is_nullish(p)
        {
            return Ok(Some(p));
        }
    }
    Ok(None)
}

/// `Number(x)` where `x` is the first non-nullish chain value (or undefined).
fn chain_number(v: Option<&Value>) -> f64 {
    match v {
        Some(x) => js_number_coerce(x),
        None => f64::NAN, // Number(undefined)
    }
}

/// `parseGrokCliModels(data)`.
pub fn parse_grok_cli_models(data: Value) -> Result<Value, String> {
    let entries = model_entries(&data)?;
    let mut seen: std::collections::HashSet<Vec<u16>> = std::collections::HashSet::new();
    let mut models: Vec<Value> = Vec::new();

    for (key, raw) in entries {
        // `typeof raw === "string" ? { id: raw } : raw`
        let wrapped;
        let item: &Value = if js_typeof(&raw) == "string" {
            wrapped = json!({ "id": raw });
            &wrapped
        } else {
            &raw
        };
        // `!item || typeof item !== "object" || Array.isArray(item)` → skip
        if js_typeof(item) != "object" || item.is_null() || matches!(item, Value::Array(_)) {
            continue;
        }

        // `String(item.id ?? item.model_id ?? item.modelId ?? item.model ??
        //   item.slug ?? key ?? item.name ?? "").trim()`
        let empty_str = Value::String(String::new());
        let key_val = key.as_ref().map(|k| Value::String(k.clone()));
        let mut id_src: Option<&Value> =
            nullish_prop(item, &["id", "model_id", "modelId", "model", "slug"])?;
        if id_src.is_none() {
            id_src = key_val.as_ref();
        }
        if id_src.is_none() {
            id_src = nullish_prop(item, &["name"])?;
        }
        let id_src = id_src.unwrap_or(&empty_str);

        let id_units = trim_units(&js_string_value(id_src)).to_vec();
        if id_units.is_empty() || !seen.insert(id_units.clone()) {
            continue;
        }

        // `name: item.display_name ?? item.displayName ?? item.name ?? id`
        // (raw value, no coercion; `id` fallback is the trimmed id string).
        let name_val = match nullish_prop(item, &["display_name", "displayName", "name"])? {
            Some(v) => v.clone(),
            None => js_bridge::js::utf16_string(&id_units),
        };

        let mut model = spread_js_ordered(item);
        js_set(&mut model, "id", js_bridge::js::utf16_string(&id_units));
        js_set(&mut model, "name", name_val);

        let context_length = chain_number(nullish_prop(
            item,
            &[
                "context_length",
                "contextLength",
                "context_window",
                "contextWindow",
            ],
        )?);
        if context_length.is_finite() && context_length > 0.0 {
            js_set(
                &mut model,
                "contextLength",
                js_bridge::js::number(context_length),
            );
        }
        let max_output = chain_number(nullish_prop(
            item,
            &["max_output_tokens", "maxOutputTokens"],
        )?);
        if max_output.is_finite() && max_output > 0.0 {
            js_set(&mut model, "maxOutputTokens", js_bridge::js::number(max_output));
        }

        if units_is(&id_units, GROK_CLI_MODEL) {
            // `model.contextLength ||= 500000` / `||= 64000` — assign when the
            // current value is JS-falsy (absent, 0, "", false, NaN, null).
            let cl = model.get("contextLength");
            if !cl.is_some_and(js_truthy) {
                js_set(&mut model, "contextLength", js_bridge::js::number(500000.0));
            }
            let mo = model.get("maxOutputTokens");
            if !mo.is_some_and(js_truthy) {
                js_set(&mut model, "maxOutputTokens", js_bridge::js::number(64000.0));
            }
        }

        models.push(Value::Object(model));
    }

    Ok(Value::Array(models))
}
