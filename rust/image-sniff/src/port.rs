//! Port of `open-sse/executors/chatgpt-web/imageSniff.js` — PNG/JPEG/GIF/WebP
//! format + dimension sniffing. `sniffImageFormat`/`sniffImageDimensions` are
//! pure; the two size-limit consts stay JS literals.
//!
//! Fidelity notes: the originals call Buffer methods (`readUInt32BE`,
//! `toString("ascii",s,e)`) and generic indexing/`.length` on the same value.
//! Only `$buffer` (real Buffer) has the readUInt*/ascii-toString methods —
//! `$bytes` (Uint8Array) `.toString()` joins "," like Array.prototype, plain
//! arrays/strings/objects follow their own ToString, and missing methods
//! throw `bytes.<method> is not a function` exactly where JS would.

use serde_json::{Map, Value};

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

fn js_to_number(v: &Value) -> f64 {
    match js_typeof(v) {
        "number" => js_bridge::js::as_number(v).unwrap_or(f64::NAN),
        "boolean" => {
            if matches!(v, Value::Bool(true)) {
                1.0
            } else {
                0.0
            }
        }
        "string" => js_str_to_number(&js_bridge::js::string_units(v).unwrap_or_default()),
        "undefined" => f64::NAN,
        "object" => {
            if v.is_null() {
                0.0
            } else if let Some(u) = js_bridge::js::string_units(v) {
                js_str_to_number(&u)
            } else {
                f64::NAN
            }
        }
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

fn js_str_to_number(units: &[u16]) -> f64 {
    // Minimal String→Number: trim ws, "", decimal, hex 0x, Infinity.
    let t: Vec<u16> = {
        let mut a = 0;
        let mut b = units.len();
        while a < b && matches!(units[a], 0x20 | 0x09 | 0x0A | 0x0D | 0x0B | 0x0C) {
            a += 1;
        }
        while b > a && matches!(units[b - 1], 0x20 | 0x09 | 0x0A | 0x0D | 0x0B | 0x0C) {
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

fn to_int32(x: f64) -> i32 {
    if !x.is_finite() || x == 0.0 {
        return 0;
    }
    let t = x.trunc();
    let m = t.rem_euclid(4294967296.0);
    if m >= 2147483648.0 {
        (m - 4294967296.0) as i32
    } else {
        m as i32
    }
}

/// `bytes.length` — generic JS length (NaN when absent; null/undefined throw).
fn b_len(v: &Value) -> Result<f64, String> {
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
                .map(js_to_number)
                .unwrap_or(f64::NAN))
        }
        _ => Ok(f64::NAN),
    }
}

/// Buffer payload for `$buffer`/`$bytes` markers.
fn marker_bytes(v: &Value) -> Option<Vec<u8>> {
    let m = marker(v, "$buffer").or_else(|| marker(v, "$bytes"))?;
    m.as_array().map(|a| {
        a.iter()
            .map(|x| {
                let n = js_to_number(x);
                if n.is_finite() {
                    n.trunc().rem_euclid(256.0) as u8
                } else {
                    0
                }
            })
            .collect()
    })
}

/// `bytes[i]` strict-equal to a byte value (JS `===`).
fn idx_eq(v: &Value, i: usize, want: u8) -> bool {
    let elem: Option<Value> = match js_typeof(v) {
        "object" => {
            if let Value::Array(a) = v {
                a.get(i).cloned()
            } else if let Some(b) = marker_bytes(v) {
                b.get(i).map(|&x| Value::from(x))
            } else {
                member_get(v, &i.to_string()).cloned()
            }
        }
        "string" => js_bridge::js::string_units(v)
            .and_then(|u| u.get(i).map(|&c| js_bridge::js::utf16_string(&[c]))),
        _ => None,
    };
    match elem {
        Some(e) => js_typeof(&e) == "number" && js_bridge::js::as_number(&e) == Some(want as f64),
        None => false,
    }
}

/// `bytes.readUIntNN(b)(e)(offset)` — Buffer-only; else TypeError.
fn b_read(v: &Value, method: &str, offset: usize, size: usize, be: bool) -> Result<u64, String> {
    let is_buf = marker(v, "$buffer").is_some();
    if !is_buf {
        return Err(format!("TypeError: bytes.{} is not a function", method));
    }
    let data = marker_bytes(v).unwrap_or_default();
    if offset + size > data.len() {
        return Err(format!(
            "RangeError: The value of \"offset\" is out of range. It must be >= 0 and <= {}. Received {}",
            data.len().saturating_sub(size),
            offset
        ));
    }
    let mut n: u64 = 0;
    if be {
        for k in 0..size {
            n = (n << 8) | data[offset + k] as u64;
        }
    } else {
        for k in (0..size).rev() {
            n = (n << 8) | data[offset + k] as u64;
        }
    }
    Ok(n)
}

fn slice_idx(x: f64, len: f64) -> usize {
    if x.is_nan() {
        return 0;
    }
    let t = x.trunc();
    let c = if t < 0.0 {
        (len + t).max(0.0)
    } else {
        t.min(len)
    };
    c.max(0.0) as usize
}

/// `bytes.toString("ascii", start, end)` per receiver type.
fn b_to_string(v: &Value, start: f64, end: f64) -> Result<String, String> {
    match js_typeof(v) {
        "object" => {
            if v.is_null() {
                return Err(
                    "TypeError: Cannot read properties of null (reading 'toString')".into(),
                );
            }
            if marker(v, "$buffer").is_some() {
                let data = marker_bytes(v).unwrap_or_default();
                let len = data.len() as f64;
                let s = slice_idx(start, len).min(data.len());
                let e = slice_idx(end, len).min(data.len());
                // JS slice: begin > end → empty.
                let bytes: Vec<u8> = if s >= e {
                    Vec::new()
                } else {
                    data[s..e].iter().map(|&b| b & 0x7f).collect()
                };
                return Ok(String::from_utf8_lossy(&bytes).into_owned());
            }
            if marker(v, "$bytes").is_some() {
                // Uint8Array.prototype.toString → join(",") of ALL elements.
                let data = marker_bytes(v).unwrap_or_default();
                return Ok(data
                    .iter()
                    .map(|b| b.to_string())
                    .collect::<Vec<_>>()
                    .join(","));
            }
            if let Value::Array(a) = v {
                // Array.prototype.toString → join(","), nullish → "".
                let mut parts = Vec::new();
                for x in a {
                    parts.push(if x.is_null() || is_undef(x) {
                        String::new()
                    } else {
                        js_plain_string(x)
                    });
                }
                return Ok(parts.join(","));
            }
            // An own `toString` member shadows Object.prototype.toString; JSON
            // args can't carry callables, so any present member is non-callable.
            if member_get(v, "toString").is_some() {
                return Err("TypeError: bytes.toString is not a function".into());
            }
            Ok("[object Object]".into())
        }
        "string" => Ok(js_bridge::js::string_units(v)
            .map(|u| String::from_utf16_lossy(&u))
            .unwrap_or_default()),
        "number" | "bigint" => {
            // Number.prototype.toString("ascii") → invalid radix RangeError.
            Err("RangeError: toString() radix must be between 2 and 36".into())
        }
        "boolean" => Ok(if matches!(v, Value::Bool(true)) {
            "true".into()
        } else {
            "false".into()
        }),
        "undefined" => {
            Err("TypeError: Cannot read properties of undefined (reading 'toString')".into())
        }
        _ => Ok("[object Object]".into()),
    }
}

fn js_plain_string(v: &Value) -> String {
    match js_typeof(v) {
        "string" => js_bridge::js::string_units(v)
            .map(|u| String::from_utf16_lossy(&u))
            .unwrap_or_default(),
        "number" => js_bridge::js::as_number(v)
            .map(js_bridge::js::number_to_string)
            .unwrap_or_default(),
        "boolean" => v.as_bool().unwrap_or(false).to_string(),
        "object" if v.is_null() => String::new(),
        _ => "[object Object]".into(),
    }
}

fn dim_obj(width: u64, height: u64) -> Value {
    dim_obj_ord(width, height, false)
}

/// jpegDimensions' literal is `{ height, width }` — key order differs.
fn dim_obj_ord(width: u64, height: u64, height_first: bool) -> Value {
    let mut o = Map::new();
    if height_first {
        o.insert("height".into(), Value::from(height));
        o.insert("width".into(), Value::from(width));
    } else {
        o.insert("width".into(), Value::from(width));
        o.insert("height".into(), Value::from(height));
    }
    Value::Object(o)
}

fn png_dimensions(b: &Value) -> Result<Value, String> {
    if b_len(b)? < 24.0 {
        return Ok(Value::Null);
    }
    if b_read(b, "readUInt32BE", 0, 4, true)? != 0x89504e47 {
        return Ok(Value::Null);
    }
    Ok(dim_obj(
        b_read(b, "readUInt32BE", 16, 4, true)?,
        b_read(b, "readUInt32BE", 20, 4, true)?,
    ))
}

fn gif_dimensions(b: &Value) -> Result<Value, String> {
    if b_len(b)? < 10.0 {
        return Ok(Value::Null);
    }
    if b_to_string(b, 0.0, 3.0)? != "GIF" {
        return Ok(Value::Null);
    }
    Ok(dim_obj(
        b_read(b, "readUInt16LE", 6, 2, false)?,
        b_read(b, "readUInt16LE", 8, 2, false)?,
    ))
}

fn webp_dimensions(b: &Value) -> Result<Value, String> {
    if b_len(b)? < 30.0 {
        return Ok(Value::Null);
    }
    if b_to_string(b, 0.0, 4.0)? != "RIFF" || b_to_string(b, 8.0, 12.0)? != "WEBP" {
        return Ok(Value::Null);
    }
    let chunk = b_to_string(b, 12.0, 16.0)?;
    if chunk == "VP8X" {
        if b_len(b)? < 30.0 {
            return Ok(Value::Null);
        }
        // bytes[24..30] bit reads — generic indexing + int32 `|`/`<<`.
        let w = 1u64.wrapping_add(
            (idx_or(b, 24) | (idx_or(b, 25) << 8) | (idx_or(b, 26) << 16)) as u64 & 0xffffff,
        );
        let h = 1u64.wrapping_add(
            (idx_or(b, 27) | (idx_or(b, 28) << 8) | (idx_or(b, 29) << 16)) as u64 & 0xffffff,
        );
        return Ok(dim_obj(w, h));
    }
    if chunk == "VP8 " {
        if b_len(b)? < 30.0 {
            return Ok(Value::Null);
        }
        return Ok(dim_obj(
            b_read(b, "readUInt16LE", 26, 2, false)? & 0x3fff,
            b_read(b, "readUInt16LE", 28, 2, false)? & 0x3fff,
        ));
    }
    if chunk == "VP8L" {
        if b_len(b)? < 25.0 {
            return Ok(Value::Null);
        }
        let bits = b_read(b, "readUInt32LE", 21, 4, false)?;
        return Ok(dim_obj((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1));
    }
    Ok(Value::Null)
}

/// `bytes[i] | 0` for the VP8X packed fields — element ToInt32, missing → 0.
fn idx_or(b: &Value, i: usize) -> u32 {
    // Only reachable for $buffer (toString("ascii") gates); generic anyway.
    if let Some(data) = marker_bytes(b) {
        return data.get(i).copied().unwrap_or(0) as u32;
    }
    match js_typeof(b) {
        "object" => {
            if let Value::Array(a) = b {
                return a
                    .get(i)
                    .map(|x| {
                        if marker(x, "$bigint").is_some() {
                            0
                        } else {
                            to_int32(js_to_number(x)) as u32
                        }
                    })
                    .unwrap_or(0);
            }
            if let Some(e) = member_get(b, &i.to_string()) {
                if marker(e, "$bigint").is_some() {
                    return 0;
                }
                return to_int32(js_to_number(e)) as u32;
            }
            0
        }
        "string" => js_bridge::js::string_units(b)
            .and_then(|u| u.get(i).copied())
            .map(|c| to_int32(js_str_to_number(&[c])) as u32)
            .unwrap_or(0),
        _ => 0,
    }
}

fn jpeg_dimensions(b: &Value) -> Result<Value, String> {
    if b_len(b)? < 4.0 || !idx_eq(b, 0, 0xff) || !idx_eq(b, 1, 0xd8) {
        return Ok(Value::Null);
    }
    let mut offset: usize = 2;
    let len = b_len(b)?;
    while (offset as f64) + 9.0 < len {
        if !idx_eq(b, offset, 0xff) {
            offset += 1;
            continue;
        }
        let marker_v = idx_num(b, offset + 1);
        // JS numeric range compares on the raw value (NaN → all false).
        let is_sof = (192.0..=195.0).contains(&marker_v)
            || (197.0..=199.0).contains(&marker_v)
            || (201.0..=203.0).contains(&marker_v)
            || (205.0..=207.0).contains(&marker_v);
        if is_sof {
            // JS literal: { height: readUInt16BE(offset+5), width: readUInt16BE(offset+7) }
            return Ok(dim_obj_ord(
                b_read(b, "readUInt16BE", offset + 7, 2, true)?,
                b_read(b, "readUInt16BE", offset + 5, 2, true)?,
                true,
            ));
        }
        if marker_v == 216.0 || marker_v == 1.0 || (208.0..=215.0).contains(&marker_v) {
            offset += 2;
            continue;
        }
        offset += 2 + b_read(b, "readUInt16BE", offset + 2, 2, true)? as usize;
    }
    Ok(Value::Null)
}

/// `bytes[i]` as f64 (undefined/missing → NaN).
fn idx_num(b: &Value, i: usize) -> f64 {
    match js_typeof(b) {
        "object" => {
            if let Value::Array(a) = b {
                a.get(i).map(js_to_number).unwrap_or(f64::NAN)
            } else if let Some(data) = marker_bytes(b) {
                data.get(i).map(|&x| x as f64).unwrap_or(f64::NAN)
            } else {
                member_get(b, &i.to_string())
                    .map(js_to_number)
                    .unwrap_or(f64::NAN)
            }
        }
        "string" => js_bridge::js::string_units(b)
            .and_then(|u| u.get(i).copied())
            .map(|c| {
                let n = js_str_to_number(&[c]);
                if n.is_finite() { n } else { f64::NAN }
            })
            .unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

/// `sniffImageFormat(bytes)` → "png"|"jpeg"|"gif"|"webp"|null.
pub fn sniff_image_format(bytes: &Value) -> Result<Value, String> {
    if b_len(bytes)? >= 8.0 && b_read(bytes, "readUInt32BE", 0, 4, true)? == 0x89504e47 {
        return Ok(Value::String("png".into()));
    }
    if b_len(bytes)? >= 3.0 && idx_eq(bytes, 0, 0xff) && idx_eq(bytes, 1, 0xd8) {
        return Ok(Value::String("jpeg".into()));
    }
    if b_len(bytes)? >= 3.0 && b_to_string(bytes, 0.0, 3.0)? == "GIF" {
        return Ok(Value::String("gif".into()));
    }
    if b_len(bytes)? >= 12.0
        && b_to_string(bytes, 0.0, 4.0)? == "RIFF"
        && b_to_string(bytes, 8.0, 12.0)? == "WEBP"
    {
        return Ok(Value::String("webp".into()));
    }
    Ok(Value::Null)
}

/// `sniffImageDimensions(bytes)` → {width,height}|null (png→jpeg→gif→webp).
pub fn sniff_image_dimensions(bytes: &Value) -> Result<Value, String> {
    for f in [
        png_dimensions,
        jpeg_dimensions,
        gif_dimensions,
        webp_dimensions,
    ] {
        let r = f(bytes)?;
        if !r.is_null() {
            return Ok(r);
        }
    }
    Ok(Value::Null)
}
