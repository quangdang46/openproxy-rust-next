//! Port of `open-sse/executors/deepseek-web/stream-format.js` — pure DeepSeek
//! stream content/citation formatting (5 exports).
//!
//! Fidelity notes: `model.toLowerCase()` / `text.replace` / `searchResults.*`
//! are method calls on arbitrary values — non-strings throw the same
//! TypeErrors V8 produces. String results return as `$utf16` markers so lone
//! surrogates survive the wire.

use serde_json::Value;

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
    match js_typeof(v) {
        "undefined" => false,
        "boolean" => matches!(v, Value::Bool(true)),
        "number" => js_bridge::js::as_number(v)
            .map(|n| n != 0.0 && !n.is_nan())
            .unwrap_or(false),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .map(|s| s != "0")
            .unwrap_or(false),
        "string" => !js_bridge::js::string_units(v).unwrap_or_default().is_empty(),
        "object" => !v.is_null(),
        _ => true,
    }
}

fn member_get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    if let Some(entries) = marker(v, "$utf16obj").and_then(|e| e.as_array()) {
        let ku: Vec<u16> = key.encode_utf16().collect();
        for pair in entries {
            if let Some(arr) = pair.as_array()
                && arr.len() == 2
                && let Some(u) = js_bridge::js::string_units(&arr[0])
                && u == ku
            {
                return Some(&arr[1]);
            }
        }
        return None;
    }
    v.as_object()?.get(key)
}

fn js_to_number(v: &Value) -> Result<f64, String> {
    match js_typeof(v) {
        "number" => Ok(js_bridge::js::as_number(v).unwrap_or(f64::NAN)),
        "boolean" => Ok(if matches!(v, Value::Bool(true)) {
            1.0
        } else {
            0.0
        }),
        "string" => Ok(js_str_to_number(
            &js_bridge::js::string_units(v).unwrap_or_default(),
        )),
        "undefined" => Ok(f64::NAN),
        "bigint" => Err("TypeError: Cannot convert a BigInt value to a number".into()),
        "object" => {
            if v.is_null() {
                Ok(0.0)
            } else if let Some(u) = js_bridge::js::string_units(v) {
                Ok(js_str_to_number(&u))
            } else if marker(v, "$bigint").is_some() {
                Err("TypeError: Cannot convert a BigInt value to a number".into())
            } else {
                Ok(f64::NAN)
            }
        }
        _ => Ok(f64::NAN),
    }
}

fn js_str_to_number(units: &[u16]) -> f64 {
    let t: Vec<u16> = {
        let mut a = 0;
        let mut b = units.len();
        while a < b && is_js_ws(units[a]) {
            a += 1;
        }
        while b > a && is_js_ws(units[b - 1]) {
            b -= 1;
        }
        units[a..b].to_vec()
    };
    if t.is_empty() {
        return 0.0;
    }
    let s = String::from_utf16_lossy(&t);
    if s == "Infinity" || s == "+Infinity" {
        return f64::INFINITY;
    }
    if s == "-Infinity" {
        return f64::NEG_INFINITY;
    }
    s.parse::<f64>().unwrap_or(f64::NAN)
}

fn is_js_ws(u: u16) -> bool {
    matches!(u,
        0x0009..=0x000D | 0x0020 | 0x00A0 | 0x1680 | 0x2000..=0x200A
        | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF)
}

/// JS `String.prototype.toLowerCase` on a string-typed value; errors mirror
/// `recv.toLowerCase()` call semantics (`model` is the source-level receiver).
fn to_lower_units(v: &Value, recv: &str) -> Result<Vec<u16>, String> {
    match js_typeof(v) {
        "string" => {
            let s = String::from_utf16_lossy(&js_bridge::js::string_units(v).unwrap_or_default());
            Ok(s.to_lowercase().encode_utf16().collect())
        }
        "object" if v.is_null() => Err("TypeError: Cannot read properties of null (reading 'toLowerCase')".to_string()),
        "undefined" => Err("TypeError: Cannot read properties of undefined (reading 'toLowerCase')".to_string()),
        _ => Err(format!("TypeError: {}.toLowerCase is not a function", recv)),
    }
}

fn units_contains(units: &[u16], needle: &str) -> bool {
    let n: Vec<u16> = needle.encode_utf16().collect();
    if n.is_empty() || units.len() < n.len() {
        return n.is_empty();
    }
    units.windows(n.len()).any(|w| w == n.as_slice())
}

fn out_string(units: Vec<u16>) -> Value {
    js_bridge::js::utf16_string(&units)
}

/// `isThinkingModel(model)`.
pub fn is_thinking_model(model: &Value) -> Result<Value, String> {
    let m = to_lower_units(model, "model")?;
    Ok(Value::Bool(
        units_contains(&m, "think") || units_contains(&m, "r1") || units_contains(&m, "reason"),
    ))
}

/// `isSearchModel(model)`.
pub fn is_search_model(model: &Value) -> Result<Value, String> {
    let m = to_lower_units(model, "model")?;
    Ok(Value::Bool(
        units_contains(&m, "search") || units_contains(&m, "fold"),
    ))
}

/// Remove all literal `FINISHED` occurrences (case-sensitive).
fn strip_finished(units: &[u16]) -> Vec<u16> {
    let needle: Vec<u16> = "FINISHED".encode_utf16().collect();
    let mut out = Vec::with_capacity(units.len());
    let mut i = 0;
    while i < units.len() {
        if i + needle.len() <= units.len() && &units[i..i + needle.len()] == needle.as_slice() {
            i += needle.len();
        } else {
            out.push(units[i]);
            i += 1;
        }
    }
    out
}

fn ascii_lower(u: u16) -> u16 {
    if (b'A' as u16..=b'Z' as u16).contains(&u) {
        u + 32
    } else {
        u
    }
}

/// `/^(SEARCH|WEB_SEARCH|SEARCHING)\s*/i` — ordered alternation, first match
/// wins (SEARCH before WEB_SEARCH before SEARCHING), then `\s*`.
fn strip_prefix(units: &[u16]) -> Vec<u16> {
    // Lowercase alternates; input units are folded via ascii_lower.
    const ALTS: [&[u16]; 3] = [
        &[115, 101, 97, 114, 99, 104],                   // search
        &[119, 101, 98, 95, 115, 101, 97, 114, 99, 104], // web_search
        &[115, 101, 97, 114, 99, 104, 105, 110, 103],    // searching
    ];
    for alt in ALTS {
        if units.len() >= alt.len()
            && units[..alt.len()]
                .iter()
                .zip(alt.iter())
                .all(|(&a, &b)| ascii_lower(a) == b)
        {
            let mut i = alt.len();
            while i < units.len() && is_js_ws(units[i]) {
                i += 1;
            }
            return units[i..].to_vec();
        }
    }
    units.to_vec()
}

/// `cleanDeepSeekToken(text)`.
pub fn clean_deep_seek_token(text: &Value) -> Result<Value, String> {
    let units = js_bridge::js::string_units(text).ok_or_else(|| {
        if text.is_null() {
            "TypeError: Cannot read properties of null (reading 'replace')".to_string()
        } else if is_undef(text) {
            "TypeError: Cannot read properties of undefined (reading 'replace')".to_string()
        } else {
            "TypeError: text.replace is not a function".to_string()
        }
    })?;
    let units = strip_prefix(&strip_finished(&units));
    Ok(out_string(units))
}

/// `/\[citation:(\d+)\]/g` — ASCII digits only, case-sensitive literal.
fn map_citations(units: &[u16], silent: bool) -> Vec<u16> {
    let mut out = Vec::with_capacity(units.len());
    let mut i = 0;
    while i < units.len() {
        // try match "[citation:"
        const PREFIX: &[u16] = &[
            91, 99, 105, 116, 97, 116, 105, 111, 110, 58, // [citation:
        ];
        if i + PREFIX.len() < units.len() && &units[i..i + PREFIX.len()] == PREFIX {
            let mut j = i + PREFIX.len();
            let d0 = j;
            while j < units.len() && (b'0' as u16..=b'9' as u16).contains(&units[j]) {
                j += 1;
            }
            if j > d0 && j < units.len() && units[j] == 93 {
                // `]` — match. silent → drop; else emit `[digits]`.
                if !silent {
                    out.push(91);
                    out.extend_from_slice(&units[d0..j]);
                    out.push(93);
                }
                i = j + 1;
                continue;
            }
        }
        out.push(units[i]);
        i += 1;
    }
    out
}

/// `formatStreamContent(raw, model)`.
pub fn format_stream_content(raw: &Value, model: &Value) -> Result<Value, String> {
    // cleanDeepSeekToken(raw) runs first — its TypeError precedes model's.
    let raw_units = js_bridge::js::string_units(raw).ok_or_else(|| {
        if raw.is_null() {
            "TypeError: Cannot read properties of null (reading 'replace')".to_string()
        } else if is_undef(raw) {
            "TypeError: Cannot read properties of undefined (reading 'replace')".to_string()
        } else {
            "TypeError: text.replace is not a function".to_string()
        }
    })?;
    let cleaned = strip_prefix(&strip_finished(&raw_units));

    // isSearchModel(model) — toLowerCase + includes.
    let lowered = to_lower_units(model, "model")?;
    let is_search = units_contains(&lowered, "search") || units_contains(&lowered, "fold");
    if !is_search {
        return Ok(out_string(cleaned));
    }
    let silent = units_contains(&lowered, "search-silent");
    Ok(out_string(map_citations(&cleaned, silent)))
}

/// JS template-literal ToString for `[${a}]: [${b}](${c})` parts.
fn template_string(v: &Value) -> Result<String, String> {
    match js_typeof(v) {
        "string" => Ok(String::from_utf16_lossy(
            &js_bridge::js::string_units(v).unwrap_or_default(),
        )),
        "number" => Ok(js_bridge::js::as_number(v)
            .map(js_bridge::js::number_to_string)
            .unwrap_or_default()),
        "boolean" => Ok(if matches!(v, Value::Bool(true)) {
            "true".into()
        } else {
            "false".into()
        }),
        "undefined" => Ok("undefined".into()),
        "bigint" => Ok(marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .unwrap_or_default()
            .to_string()),
        "object" => {
            if v.is_null() {
                Ok("null".into())
            } else if marker(v, "$buffer").is_some() {
                // Buffer.prototype.toString() → UTF-8 decode.
                let data = marker(v, "$buffer")
                    .and_then(|m| m.as_array())
                    .map(|a| {
                        a.iter()
                            .map(|x| {
                                let n = js_to_number(x).unwrap_or(f64::NAN);
                                if n.is_finite() {
                                    n.trunc().rem_euclid(256.0) as u8
                                } else {
                                    0
                                }
                            })
                            .collect::<Vec<u8>>()
                    })
                    .unwrap_or_default();
                Ok(String::from_utf8_lossy(&data).into_owned())
            } else if marker(v, "$bytes").is_some() {
                // Uint8Array.prototype.toString → join(",") of coerced bytes.
                let data = marker(v, "$bytes")
                    .and_then(|m| m.as_array())
                    .map(|a| {
                        a.iter()
                            .map(|x| {
                                let n = js_to_number(x).unwrap_or(f64::NAN);
                                if n.is_finite() {
                                    (n.trunc().rem_euclid(256.0)) as u8
                                } else {
                                    0
                                }
                            })
                            .map(|b| b.to_string())
                            .collect::<Vec<_>>()
                            .join(",")
                    })
                    .unwrap_or_default();
                Ok(data)
            } else if let Value::Array(items) = v {
                let mut parts = Vec::new();
                for x in items {
                    parts.push(if x.is_null() || is_undef(x) {
                        String::new()
                    } else {
                        template_string(x)?
                    });
                }
                Ok(parts.join(","))
            } else {
                Ok("[object Object]".into())
            }
        }
        _ => Ok(String::new()),
    }
}

/// `searchResults.length` — generic JS length.
fn coll_len(v: &Value) -> Result<f64, String> {
    if v.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'length')".into());
    }
    if is_undef(v) {
        return Err("TypeError: Cannot read properties of undefined (reading 'length')".into());
    }
    match js_typeof(v) {
        "string" => Ok(js_bridge::js::string_units(v).unwrap_or_default().len() as f64),
        "object" => {
            if let Value::Array(a) = v {
                return Ok(a.len() as f64);
            }
            if marker(v, "$bytes").is_some() || marker(v, "$buffer").is_some() {
                return Ok(marker(v, "$bytes")
                    .or_else(|| marker(v, "$buffer"))
                    .and_then(|m| m.as_array())
                    .map(|a| a.len())
                    .unwrap_or(0) as f64);
            }
            Ok(member_get(v, "length")
                .map(|x| js_to_number(x).unwrap_or(f64::NAN))
                .unwrap_or(f64::NAN))
        }
        _ => Ok(f64::NAN),
    }
}

/// `appendSearchCitations(searchResults, model)`.
pub fn append_search_citations(search_results: &Value, model: &Value) -> Result<Value, String> {
    if coll_len(search_results)? == 0.0 {
        return Ok(out_string(Vec::new()));
    }
    // `|| model.toLowerCase().includes("search-silent")`
    let lowered = to_lower_units(model, "model")?;
    if units_contains(&lowered, "search-silent") {
        return Ok(out_string(Vec::new()));
    }
    // `searchResults.filter(...)` — only arrays (+ typed markers → all drop).
    let items: &[Value] = match js_typeof(search_results) {
        "object" => {
            if let Value::Array(a) = search_results {
                a
            } else if marker(search_results, "$bytes").is_some()
                || marker(search_results, "$buffer").is_some()
            {
                // TypedArray/Buffer.filter exists; numeric elements have no
                // cite_index → everything is filtered out → join → "".
                return Ok(out_string(Vec::new()));
            } else {
                return Err("TypeError: searchResults.filter is not a function".into());
            }
        }
        "string" => {
            return Err("TypeError: searchResults.filter is not a function".into());
        }
        _ => {
            // number/bool/undefined/null already threw or are non-callable.
            return Err("TypeError: searchResults.filter is not a function".into());
        }
    };

    // .filter(r => r.cite_index) — member access throws on null/undefined r.
    let mut kept: Vec<&Value> = Vec::new();
    for r in items {
        let ci = match js_typeof(r) {
            "object" if r.is_null() => {
                return Err(
                    "TypeError: Cannot read properties of null (reading 'cite_index')".into(),
                );
            }
            "undefined" => {
                return Err(
                    "TypeError: Cannot read properties of undefined (reading 'cite_index')".into(),
                );
            }
            "object" => member_get(r, "cite_index").cloned(),
            _ => None, // primitives: member access yields undefined
        };
        if ci.as_ref().map(js_truthy).unwrap_or(false) {
            kept.push(r);
        }
    }

    // .sort((a,b) => (a.cite_index||0) - (b.cite_index||0)) — stable; NaN → +0.
    let ci_num = |r: &Value| -> Result<f64, String> {
        let ci = match js_typeof(r) {
            "object" if !r.is_null() => member_get(r, "cite_index").cloned(),
            _ => None,
        };
        let v = match ci {
            Some(c) if js_truthy(&c) => c,
            _ => Value::from(0),
        };
        js_to_number(&v)
    };
    let mut keyed: Vec<(f64, &Value)> = Vec::with_capacity(kept.len());
    for r in kept {
        keyed.push((ci_num(r)?, r));
    }
    keyed.sort_by(|a, b| {
        let d = a.0 - b.0;
        if d.is_nan() {
            std::cmp::Ordering::Equal
        } else if d < 0.0 {
            std::cmp::Ordering::Less
        } else if d > 0.0 {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });

    // .map(r => `[${r.cite_index}]: [${r.title}](${r.url})`).join("\n")
    let mut lines: Vec<String> = Vec::with_capacity(keyed.len());
    for (_, r) in keyed {
        // member missing → undefined → "undefined" in template
        let ci_v = match js_typeof(r) {
            "object" if !r.is_null() => member_get(r, "cite_index")
                .cloned()
                .unwrap_or_else(is_undef_value),
            _ => is_undef_value(),
        };
        let title_v = match js_typeof(r) {
            "object" if !r.is_null() => member_get(r, "title")
                .cloned()
                .unwrap_or_else(is_undef_value),
            _ => is_undef_value(),
        };
        let url_v = match js_typeof(r) {
            "object" if !r.is_null() => {
                member_get(r, "url").cloned().unwrap_or_else(is_undef_value)
            }
            _ => is_undef_value(),
        };
        lines.push(format!(
            "[{}]: [{}]({})",
            template_string(&ci_v)?,
            template_string(&title_v)?,
            template_string(&url_v)?
        ));
    }
    Ok(out_string(lines.join("\n").encode_utf16().collect()))
}

fn is_undef_value() -> Value {
    js_bridge::js::undefined()
}
