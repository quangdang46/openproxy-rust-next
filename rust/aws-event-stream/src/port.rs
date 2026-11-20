//! The Rust port of `open-sse/utils/awsEventStream.js` (codec half).
//!
//! `crc32` + `encodeEventFrame`. `parseEventFrame` stays JS (`js_only`:
//! `instanceof Uint8Array` identity cannot cross the bridge).
//!
//! Byte output returns `{"$bytes": [...]}` — `index.cjs` revives it to a
//! `Uint8Array` (marker revival applied to the wire decoder).

#![forbid(unsafe_code)]

use serde_json::Value;
use std::sync::LazyLock;

static CRC32_TABLE: LazyLock<[u32; 256]> = LazyLock::new(|| {
    let mut t = [0u32; 256];
    for (i, slot) in t.iter_mut().enumerate() {
        let mut v = i as u32;
        for _ in 0..8 {
            v = (v >> 1) ^ if v & 1 != 0 { 0xedb8_8320 } else { 0 };
        }
        *slot = v;
    }
    t
});

fn crc32_bytes(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in data {
        crc = CRC32_TABLE[((crc ^ b as u32) & 0xff) as usize] ^ (crc >> 8);
    }
    crc ^ 0xffff_ffff
}

fn is_undef(v: &Value) -> bool {
    crate::js::is_undefined(v)
}

/// Marker unwrap: `{"$bytes": [u8…]}` → bytes (Uint8Array across the wire).
fn as_bytes(v: &Value) -> Option<Vec<u8>> {
    let o = v.as_object()?;
    if o.len() != 1 {
        return None;
    }
    o.get("$bytes")?
        .as_array()?
        .iter()
        .map(|n| n.as_u64().and_then(|u| u8::try_from(u).ok()))
        .collect()
}

/// JS `Number(str)` — needed for `crc ^ byte` ToInt32 coercion of strings.
fn js_str_to_number(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() {
        return 0.0;
    }
    let (sign, rest) = match t.strip_prefix('-') {
        Some(r) => (-1.0f64, r),
        None => (1.0, t.strip_prefix('+').unwrap_or(t)),
    };
    if (rest.starts_with("0x") || rest.starts_with("0X")) && !t.starts_with(['-', '+']) {
        let h = &rest[2..];
        if !h.is_empty() && h.chars().all(|c| c.is_ascii_hexdigit()) {
            return u128::from_str_radix(h, 16)
                .map(|v| v as f64)
                .unwrap_or(f64::INFINITY);
        }
        return f64::NAN;
    }
    if rest == "Infinity" {
        return sign * f64::INFINITY;
    }
    // Full JS whitespace set is approximated by trim() plus common extras.
    sign * rest.parse::<f64>().unwrap_or_else(|_| {
        // try again after trimming JS-only whitespace chars Rust misses
        let t2 = s.trim_matches(|c: char| {
            matches!(
                c,
                '\u{a0}' | '\u{1680}' | '\u{2000}'
                    ..='\u{200a}'
                        | '\u{2028}'
                        | '\u{2029}'
                        | '\u{202f}'
                        | '\u{205f}'
                        | '\u{3000}'
                        | '\u{feff}'
            )
        });
        t2.parse::<f64>().unwrap_or(f64::NAN)
    })
}

/// JS `ToNumber` for one iterable byte element.
fn to_number(v: &Value) -> f64 {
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
            // Array→String→join(",") then ToNumber
            let joined = items
                .iter()
                .map(|x| match x {
                    Value::Null => String::new(),
                    Value::Bool(b) => b.to_string(),
                    Value::Number(n) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
                    Value::String(s) => s.clone(),
                    _ => String::new(),
                })
                .collect::<Vec<_>>()
                .join(",");
            js_str_to_number(&joined)
        }
        Value::Object(o) => {
            if let Some(n) = crate::js::as_number(v) {
                n
            } else if let Some(units) = crate::js::string_units(v) {
                js_str_to_number(&String::from_utf16_lossy(&units))
            } else if o.contains_key("$bytes") {
                // Uint8Array → "1,2,3" join
                let joined = as_bytes(v)
                    .unwrap_or_default()
                    .iter()
                    .map(|b| b.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                js_str_to_number(&joined)
            } else {
                f64::NAN
            }
        }
    }
}

/// `for (const byte of bytes)` element stream, or the V8 TypeError.
fn iter_bytes(v: &Value) -> Result<Vec<Value>, String> {
    match v {
        Value::String(s) => {
            // for-of yields code points; each ToInt32(char) via ToNumber
            Ok(s.chars().map(|c| Value::String(c.to_string())).collect())
        }
        Value::Array(items) => Ok(items.clone()),
        Value::Object(o) => {
            if let Some(b) = as_bytes(v) {
                return Ok(b.into_iter().map(Value::from).collect());
            }
            if let Some(units) = crate::js::string_units(v) {
                let s = String::from_utf16_lossy(&units);
                return Ok(s.chars().map(|c| Value::String(c.to_string())).collect());
            }
            if o.contains_key("$map") {
                // Map yields [k,v] pairs → ToInt32([k,v]) → NaN→0 unless "k,v" numeric
                let pairs = o
                    .get("$map")
                    .and_then(|m| m.as_array())
                    .cloned()
                    .unwrap_or_default();
                return Ok(pairs
                    .into_iter()
                    .map(|p| match p {
                        Value::Array(kv) => Value::Array(kv),
                        other => other,
                    })
                    .collect());
            }
            if o.contains_key("$set") {
                return Ok(o
                    .get("$set")
                    .and_then(|s| s.as_array())
                    .cloned()
                    .unwrap_or_default());
            }
            if crate::js::as_number(v).is_some() {
                return Err("TypeError: bytes is not iterable".to_string());
            }
            Err("TypeError: bytes is not iterable".to_string())
        }
        _ => Err("TypeError: bytes is not iterable".to_string()),
    }
}

/// JS `ToInt32(ToNumber(v))` as u32 bit pattern.
fn to_int32(v: &Value) -> u32 {
    let n = to_number(v);
    if !n.is_finite() {
        return 0;
    }
    // truncate toward zero, mod 2^32
    let t = n.trunc();
    let m = t.rem_euclid(4294967296.0);
    if m >= 2147483648.0 {
        (m - 4294967296.0) as i32 as u32
    } else {
        m as i32 as u32
    }
}

/// Port of `crc32` (`open-sse/utils/awsEventStream.js:23`).
pub fn crc32(bytes: Value) -> Result<Value, String> {
    let items = iter_bytes(&bytes)?;
    let mut crc = 0xffff_ffffu32;
    for item in &items {
        let b = to_int32(item);
        crc = CRC32_TABLE[((crc ^ b) & 0xff) as usize] ^ (crc >> 8);
    }
    Ok(Value::from(crc ^ 0xffff_ffff))
}

/// JS `String(v)` coercion for header values.
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => crate::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if is_undef(x) || matches!(x, Value::Null) {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => {
            if let Some(n) = crate::js::as_number(v) {
                crate::js::number_to_string(n)
            } else if let Some(units) = crate::js::string_units(v) {
                String::from_utf16_lossy(&units).to_string()
            } else if let Some(b) = as_bytes(v) {
                b.iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            } else if let Some(m) = v.as_object().and_then(|o| o.get("$map")) {
                let _ = m;
                "[object Map]".to_string()
            } else if v.as_object().is_some_and(|o| o.contains_key("$set")) {
                "[object Set]".to_string()
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// `Object.entries(obj)` key order: canonical array-index keys ascending,
/// then remaining string keys in insertion order.
fn entries_ordered(map: &serde_json::Map<String, Value>) -> Vec<(String, Value)> {
    let mut index_keys: Vec<(u64, String, Value)> = Vec::new();
    let mut rest: Vec<(String, Value)> = Vec::new();
    for (k, v) in map {
        // JS array index: canonical numeric string, 0 <= i < 2^32-1
        if !k.is_empty()
            && k.len() <= 10
            && k.chars().all(|c| c.is_ascii_digit())
            && (k == "0" || !k.starts_with('0'))
            && k.parse::<u64>().is_ok_and(|n| n < 4_294_967_295)
        {
            let n = k.parse::<u64>().unwrap_or(0);
            index_keys.push((n, k.clone(), v.clone()));
            continue;
        }
        rest.push((k.clone(), v.clone()));
    }
    index_keys.sort_by_key(|(n, _, _)| *n);
    index_keys
        .into_iter()
        .map(|(_, k, v)| (k, v))
        .chain(rest)
        .collect()
}

/// JS `JSON.stringify` for a wire value (markers included).
fn js_json_stringify(v: &Value) -> Option<String> {
    let mut out = String::new();
    write_json(v, &mut out);
    Some(out)
}

fn write_json(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::String(s) => out.push_str(&serde_json::to_string(s).unwrap_or_default()),
        Value::Number(n) => {
            let f = n.as_f64().unwrap_or(f64::NAN);
            if f.is_finite() {
                out.push_str(&crate::js::number_to_string(f));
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
                if is_undef(item) {
                    out.push_str("null");
                } else {
                    write_json(item, out);
                }
            }
            out.push(']');
        }
        Value::Object(o) => {
            // Uint8Array payload → {"0":b0,"1":b1,...}
            if let Some(b) = as_bytes(v) {
                out.push('{');
                for (i, byte) in b.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&format!("\"{i}\":{byte}"));
                }
                out.push('}');
                return;
            }
            if o.len() == 1 {
                if let Some(n) = crate::js::as_number(v) {
                    if n.is_finite() {
                        out.push_str(&crate::js::number_to_string(n));
                    } else {
                        out.push_str("null");
                    }
                    return;
                }
                if let Some(s) = crate::js::string_units(v) {
                    out.push_str(
                        &serde_json::to_string(&String::from_utf16_lossy(&s)).unwrap_or_default(),
                    );
                    return;
                }
                if is_undef(v) {
                    // top-level undefined → JSON.stringify returns undefined;
                    // handled by caller, unreachable here for object members
                    out.push_str("null");
                    return;
                }
            }
            out.push('{');
            let mut first = true;
            for (k, val) in o {
                if is_undef(val) {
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

/// Port of `encodeEventFrame` (`open-sse/utils/awsEventStream.js:147`).
pub fn encode_event_frame(headers: Value, payload: Value) -> Result<Value, String> {
    // headers default {} applies only to undefined; null throws in Object.entries.
    let headers = if is_undef(&headers) {
        Value::Object(serde_json::Map::new())
    } else {
        headers
    };
    if matches!(headers, Value::Null) {
        return Err("TypeError: Cannot convert undefined or null to object".to_string());
    }

    // Object.entries semantics per input kind.
    let entries: Vec<(String, Value)> = match &headers {
        Value::Object(o) => {
            if let Some(b) = as_bytes(&headers) {
                // Uint8Array → indexed entries with byte values
                b.iter()
                    .enumerate()
                    .map(|(i, byte)| (i.to_string(), Value::from(*byte)))
                    .collect()
            } else {
                entries_ordered(o)
            }
        }
        // Object.entries on a string indexes UTF-16 code UNITS.
        Value::String(s) => s
            .encode_utf16()
            .enumerate()
            .map(|(i, u)| (i.to_string(), Value::String(String::from_utf16_lossy(&[u]))))
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v.clone()))
            .collect(),
        // number/bool → no enumerable own props → []
        _ => Vec::new(),
    };

    // Build header chunks: [nameLen u8][name utf8][type=7][valueLen u16][value utf8]
    let mut header_bytes = Vec::new();
    for (name, value) in &entries {
        let name_bytes = name.as_bytes().to_vec(); // keys are already valid UTF-8 Rust strings
        let value_str = js_to_string(value);
        let value_bytes = utf8_encode_lossy(&value_str);
        header_bytes.push((name_bytes.len() & 0xff) as u8);
        header_bytes.extend_from_slice(&name_bytes);
        header_bytes.push(7); // string type
        let vlen = (value_bytes.len() & 0xffff) as u16;
        header_bytes.extend_from_slice(&vlen.to_be_bytes());
        header_bytes.extend_from_slice(&value_bytes);
    }
    let headers_length = header_bytes.len() as u32;

    // payload: default null; undefined marker → null → empty.
    let payload_bytes: Vec<u8> = if is_undef(&payload) || matches!(payload, Value::Null) {
        Vec::new()
    } else {
        match js_json_stringify(&payload) {
            Some(s) => utf8_encode_lossy(&s),
            None => Vec::new(),
        }
    };

    let total_length = 16u32 + headers_length + payload_bytes.len() as u32;
    let mut frame = vec![0u8; total_length as usize];
    frame[0..4].copy_from_slice(&total_length.to_be_bytes());
    frame[4..8].copy_from_slice(&headers_length.to_be_bytes());
    let prelude_crc = crc32_bytes(&frame[0..8]);
    frame[8..12].copy_from_slice(&prelude_crc.to_be_bytes());
    let mut offset = 12usize;
    frame[offset..offset + header_bytes.len()].copy_from_slice(&header_bytes);
    offset += header_bytes.len();
    frame[offset..offset + payload_bytes.len()].copy_from_slice(&payload_bytes);
    let msg_crc = crc32_bytes(&frame[..total_length as usize - 4]);
    frame[total_length as usize - 4..].copy_from_slice(&msg_crc.to_be_bytes());

    Ok(serde_json::json!({ "$bytes": frame }))
}

/// TextEncoder.encode equivalent: UTF-8 with lone-surrogate → U+FFFD.
/// Rust Strings are already valid UTF-8 (lossy-decoded at the wire), so this
/// is identity for well-formed input.
fn utf8_encode_lossy(s: &str) -> Vec<u8> {
    s.as_bytes().to_vec()
}
