//! The Rust port of `src/lib/db/helpers/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::Value;

/// `str == null`: JS null or the `undefined` wire marker.
fn is_nullish(v: &Value) -> bool {
    v.is_null() || js_bridge::js::is_undefined(v)
}

/// The JS string a wire value carries, plain or `$utf16`-marked.
fn as_js_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        _ => js_bridge::js::string_units(v).map(|u| String::from_utf16_lossy(&u)),
    }
}

/// Port of `parseJson` (`src/lib/db/helpers/jsonCol.js:1`).
pub fn parse_json(
    str: serde_json::Value,
    fallback: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    if is_nullish(&str) {
        return Ok(fallback.unwrap_or(Value::Null));
    }
    let Some(text) = as_js_string(&str) else {
        return Ok(str);
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(v) => Ok(v),
        Err(_) => {
            // JSON.parse accepts numbers that overflow f64 ("1e999" -> Infinity);
            // serde_json rejects them. A bare JSON number literal still parses.
            let t = text.trim();
            if is_json_number(t)
                && let Ok(n) = t.parse::<f64>()
            {
                return Ok(js_bridge::js::number(n));
            }
            Ok(fallback.unwrap_or(Value::Null))
        }
    }
}

/// Whether `s` is a JSON number literal (the only input JSON.parse accepts that
/// serde_json's Value parser rejects on f64 overflow).
fn is_json_number(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && b[i] == b'-' {
        i += 1;
    }
    if i >= b.len() {
        return false;
    }
    if b[i] == b'0' {
        i += 1;
    } else if b[i].is_ascii_digit() {
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    } else {
        return false;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return false;
        }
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

/// Port of `stringifyJson` (`src/lib/db/helpers/jsonCol.js:7`).
pub fn stringify_json(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let value = if is_nullish(&value) {
        Value::Null
    } else {
        value
    };
    let mut out = String::new();
    write_json(&value, &mut out);
    Ok(Value::String(out))
}

/// `JSON.stringify` over a wire value: `$undefined` markers drop object properties and
/// become `null` in arrays, `$num` markers print as JS numbers (non-finite -> `null`),
/// `$utf16` markers print as strings, numbers print with JS `Number::toString` rules.
fn write_json(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::String(s) => out.push_str(&serde_json::to_string(s).unwrap_or_default()),
        Value::Number(n) => {
            let f = n.as_f64().unwrap_or(f64::NAN);
            if f.is_finite() {
                out.push_str(&js_bridge::js::number_to_string(f));
            } else {
                out.push_str("null");
            }
        }
        Value::Array(arr) => {
            out.push('[');
            for (i, item) in arr.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                if is_undefined_marker(item) {
                    out.push_str("null");
                } else {
                    write_json(item, out);
                }
            }
            out.push(']');
        }
        Value::Object(o) => {
            if o.len() == 1 {
                if let Some(n) = js_bridge::js::as_number(v) {
                    if n.is_finite() {
                        out.push_str(&js_bridge::js::number_to_string(n));
                    } else {
                        out.push_str("null");
                    }
                    return;
                }
                if let Some(s) = string_units_string(v) {
                    out.push_str(&serde_json::to_string(&s).unwrap_or_default());
                    return;
                }
            }
            out.push('{');
            let mut first = true;
            for (k, val) in o {
                if is_undefined_marker(val) {
                    continue;
                }
                if !first {
                    out.push(',');
                }
                first = false;
                out.push_str(&serde_json::to_string(k).unwrap_or_default());
                out.push(':');
                write_json(val, out);
            }
            out.push('}');
        }
    }
}

fn is_undefined_marker(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn string_units_string(v: &Value) -> Option<String> {
    js_bridge::js::string_units(v).map(|u| String::from_utf16_lossy(&u))
}

/// Port of `stripNullBytes` (`src/lib/db/helpers/nullBytes.js:24`).
pub fn strip_null_bytes(value: serde_json::Value) -> Result<serde_json::Value, String> {
    match &value {
        Value::String(s) => {
            if s.contains('\0') {
                Ok(Value::String(s.replace('\0', "")))
            } else {
                Ok(value)
            }
        }
        _ => {
            if let Some(units) = js_bridge::js::string_units(&value)
                && units.contains(&0)
            {
                let kept: Vec<u16> = units.into_iter().filter(|&u| u != 0).collect();
                return Ok(js_bridge::js::utf16_string(&kept));
            }
            Ok(value)
        }
    }
}
