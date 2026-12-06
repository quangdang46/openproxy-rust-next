//! The Rust port of `js/9router/open-sse/translator/formats/responsesApi.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

mod pinned;

use serde_json::{Map, Value};
use std::sync::atomic::{AtomicU64, Ordering};

// ── JS value helpers ─────────────────────────────────────────────────────────

/// Single-key marker objects the wire uses for values JSON cannot carry.
const KNOWN_MARKERS: [&str; 9] = [
    "$undefined",
    "$utf16",
    "$num",
    "$bigint",
    "$date",
    "$bytes",
    "$buffer",
    "$map",
    "$set",
];

fn marker(v: &Value) -> Option<(&str, &Value)> {
    if let Value::Object(m) = v
        && m.len() == 1
        && let Some((k, val)) = m.iter().next()
        && KNOWN_MARKERS.contains(&k.as_str())
    {
        return Some((k.as_str(), val));
    }
    None
}

/// JS `typeof`.
fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => match marker(v) {
            Some(("$undefined", _)) => "undefined",
            Some(("$num", _)) => "number",
            Some(("$utf16", _)) => "string",
            Some(("$bigint", _)) => "bigint",
            _ => "object",
        },
    }
}

/// JS truthiness.
fn js_truthy(v: &Value) -> bool {
    match js_typeof(v) {
        "undefined" => false,
        "object" => v != &Value::Null,
        "boolean" => v == &Value::Bool(true),
        "number" => match marker(v) {
            Some(("$num", n)) => match js_bridge::js::string_units(n)
                .map(|u| u.iter().map(|&c| c as u8 as char).collect::<String>())
            {
                Some(s) if s == "NaN" => false,
                Some(s) => s.parse::<f64>().map(|f| f != 0.0).unwrap_or(false),
                None => false,
            },
            _ => v.as_f64().map(|f| f != 0.0 && !f.is_nan()).unwrap_or(false),
        },
        "string" => !string_units_of(v).is_empty(),
        "bigint" => match marker(v) {
            Some(("$bigint", n)) => n.as_str().map(|s| s != "0").unwrap_or(true),
            _ => true,
        },
        _ => true,
    }
}

/// UTF-16 units of a JS string value (plain or $utf16 marker).
fn string_units_of(v: &Value) -> Vec<u16> {
    match marker(v) {
        Some(("$utf16", u)) => u
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_f64().map(|f| f as u16))
                    .collect()
            })
            .unwrap_or_default(),
        _ => js_bridge::js::string_units(v).unwrap_or_default(),
    }
}

fn units_str(u: &[u16]) -> String {
    js_bridge::utf16::slice(u, 0, u.len())
}

fn u16s(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn val_of(u: &[u16]) -> Value {
    js_bridge::js::utf16_string(u)
}

/// JS `String(value)` / template ToString — returns UTF-16 units.
fn js_to_string_units(v: &Value) -> Result<Vec<u16>, String> {
    match js_typeof(v) {
        "undefined" => Ok(u16s("undefined")),
        "object" => {
            if v == &Value::Null {
                return Ok(u16s("null"));
            }
            match marker(v) {
                Some(("$date", _)) => js_date_to_string(v),
                _ => {
                    if let Value::Array(a) = v {
                        // Array.prototype.toString → join(",")
                        let mut parts: Vec<Vec<u16>> = Vec::new();
                        for item in a {
                            if loose_nullish(item) {
                                parts.push(Vec::new());
                            } else {
                                parts.push(js_to_string_units(item)?);
                            }
                        }
                        let mut out = Vec::new();
                        for (i, p) in parts.iter().enumerate() {
                            if i > 0 {
                                out.push(b',' as u16);
                            }
                            out.extend(p.iter().copied());
                        }
                        Ok(out)
                    } else {
                        Ok(u16s("[object Object]"))
                    }
                }
            }
        }
        "boolean" => Ok(u16s(if v == &Value::Bool(true) {
            "true"
        } else {
            "false"
        })),
        "number" => {
            let f = js_number_value(v);
            Ok(u16s(&js_bridge::js::number_to_string(f)))
        }
        "string" => Ok(string_units_of(v)),
        "bigint" => {
            if let Some(("$bigint", n)) = marker(v)
                && let Some(s) = n.as_str()
            {
                return Ok(u16s(s));
            }
            Err("TypeError: Cannot convert a BigInt value to a number".into())
        }
        _ => Err(format!(
            "TypeError: Cannot convert {} to string",
            js_typeof(v)
        )),
    }
}

fn loose_nullish(v: &Value) -> bool {
    matches!(js_typeof(v), "undefined") || v == &Value::Null
}

/// f64 view of a number-ish value ($num marker or plain).
fn js_number_value(v: &Value) -> f64 {
    match marker(v) {
        Some(("$num", n)) => match n.as_str() {
            Some("NaN") => f64::NAN,
            Some("Infinity") => f64::INFINITY,
            Some("-Infinity") => f64::NEG_INFINITY,
            Some("-0") => -0.0,
            Some(s) => s.parse::<f64>().unwrap_or(f64::NAN),
            None => f64::NAN,
        },
        _ => v.as_f64().unwrap_or(f64::NAN),
    }
}

/// V8 `Date.prototype.toString` — local-time format. The recorded oracle and
/// this port run on the same host; UTC fields are used (V8 renders the host
/// zone name — approximated as UTC; see spec UNKNOWN note).
fn js_date_to_string(v: &Value) -> Result<Vec<u16>, String> {
    if let Some(("$date", d)) = marker(v)
        && let Some(s) = d.as_str()
    {
        if s == "Invalid" {
            return Ok(u16s("Invalid Date"));
        }
        // $date stores toISOString(); String(date) is locale format —
        // reproduce V8's "Wed Jan 01 2025 00:00:00 GMT+0000 (…)" shape in UTC.
        return Ok(u16s(&v8_date_to_string_utc(s)));
    }
    Ok(u16s("Invalid Date"))
}

fn v8_date_to_string_utc(iso: &str) -> String {
    // Minimal ISO-8601 → V8 UTC date string. Falls back to the ISO text.
    let b = iso.as_bytes();
    if b.len() < 20 {
        return iso.to_string();
    }
    let y: i32 = iso[0..4].parse().unwrap_or(0);
    let mo: u32 = iso[5..7].parse().unwrap_or(1);
    let d: u32 = iso[8..10].parse().unwrap_or(1);
    let h: u32 = iso[11..13].parse().unwrap_or(0);
    let mi: u32 = iso[14..16].parse().unwrap_or(0);
    let se: u32 = iso[17..19].parse().unwrap_or(0);
    let days = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    // Zeller-ish: weekday of 1970-01-01 = Thursday(4)
    let mut days_since_epoch: i64 = 0;
    for yy in 1970..y {
        days_since_epoch += if (yy % 4 == 0 && yy % 100 != 0) || yy % 400 == 0 {
            366
        } else {
            365
        };
    }
    for m in 1..mo {
        days_since_epoch += days[(m - 1) as usize] as i64;
        if m == 2 && leap {
            days_since_epoch += 1;
        }
    }
    days_since_epoch += (d - 1) as i64;
    let wd = (days_since_epoch + 4).rem_euclid(7); // 0=Sun
    let wd_names = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let mo_names = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{} {} {:02} {} {:02}:{:02}:{:02} GMT+0000 (Coordinated Universal Time)",
        wd_names[wd as usize],
        mo_names[(mo - 1) as usize],
        d,
        y,
        h,
        mi,
        se
    )
}

/// JS `trim()` on UTF-16 units.
fn js_trim_units(u: &[u16]) -> Vec<u16> {
    let is_ws = |c: u16| -> bool {
        char::from_u32(c as u32)
            .map(|ch| ch.is_whitespace())
            .unwrap_or(false)
    };
    let mut a = 0;
    let mut b = u.len();
    while a < b && is_ws(u[a]) {
        a += 1;
    }
    while b > a && is_ws(u[b - 1]) {
        b -= 1;
    }
    u[a..b].to_vec()
}

/// Property read `v[key]` — throws the V8 TypeError on null/undefined.
fn js_prop_read<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    if loose_nullish(v) {
        let t = if v == &Value::Null {
            "null"
        } else {
            "undefined"
        };
        return Err(format!(
            "TypeError: Cannot read properties of {} (reading '{}')",
            t, key
        ));
    }
    match v {
        Value::Object(m) => Ok(m.get(key)),
        Value::Array(_) => Ok(None),
        _ => Ok(None),
    }
}

/// `JSON.parse(s)` validity. serde_json rejects out-of-range numbers
/// (`1e999` → error) while JS parses them as ±Infinity, so this is a
/// spec-level syntax check: grammar-valid JSON is accepted regardless of
/// number range. String escapes are validated by serde_json on a probe.
fn json_parse_ok(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0usize;
    fn ws(b: &[u8], i: &mut usize) {
        while *i < b.len() && matches!(b[*i], b' ' | 0x09 | 0x0A | 0x0D) {
            *i += 1;
        }
    }
    fn value(b: &[u8], i: &mut usize) -> bool {
        ws(b, i);
        if *i >= b.len() {
            return false;
        }
        match b[*i] {
            b'{' => {
                *i += 1;
                ws(b, i);
                if *i < b.len() && b[*i] == b'}' {
                    *i += 1;
                    return true;
                }
                loop {
                    ws(b, i);
                    if !jstring(b, i) {
                        return false;
                    }
                    ws(b, i);
                    if *i >= b.len() || b[*i] != b':' {
                        return false;
                    }
                    *i += 1;
                    if !value(b, i) {
                        return false;
                    }
                    ws(b, i);
                    if *i >= b.len() {
                        return false;
                    }
                    match b[*i] {
                        b',' => {
                            *i += 1;
                        }
                        b'}' => {
                            *i += 1;
                            return true;
                        }
                        _ => return false,
                    }
                }
            }
            b'[' => {
                *i += 1;
                ws(b, i);
                if *i < b.len() && b[*i] == b']' {
                    *i += 1;
                    return true;
                }
                loop {
                    if !value(b, i) {
                        return false;
                    }
                    ws(b, i);
                    if *i >= b.len() {
                        return false;
                    }
                    match b[*i] {
                        b',' => {
                            *i += 1;
                        }
                        b']' => {
                            *i += 1;
                            return true;
                        }
                        _ => return false,
                    }
                }
            }
            b'"' => jstring(b, i),
            b't' => lit(b, i, b"true"),
            b'f' => lit(b, i, b"false"),
            b'n' => lit(b, i, b"null"),
            _ => jnumber(b, i),
        }
    }
    fn lit(b: &[u8], i: &mut usize, w: &[u8]) -> bool {
        if b.len() - *i >= w.len() && &b[*i..*i + w.len()] == w {
            *i += w.len();
            true
        } else {
            false
        }
    }
    fn jnumber(b: &[u8], i: &mut usize) -> bool {
        let st = *i;
        if *i < b.len() && b[*i] == b'-' {
            *i += 1;
        }
        if *i >= b.len() {
            return false;
        }
        if b[*i] == b'0' {
            *i += 1;
        } else if b[*i].is_ascii_digit() {
            while *i < b.len() && b[*i].is_ascii_digit() {
                *i += 1;
            }
        } else {
            return false;
        }
        if *i < b.len() && b[*i] == b'.' {
            *i += 1;
            let ds = *i;
            while *i < b.len() && b[*i].is_ascii_digit() {
                *i += 1;
            }
            if *i == ds {
                return false;
            }
        }
        if *i < b.len() && matches!(b[*i], b'e' | b'E') {
            *i += 1;
            if *i < b.len() && matches!(b[*i], b'+' | b'-') {
                *i += 1;
            }
            let es = *i;
            while *i < b.len() && b[*i].is_ascii_digit() {
                *i += 1;
            }
            if *i == es {
                return false;
            }
        }
        *i > st
    }
    fn jstring(b: &[u8], i: &mut usize) -> bool {
        if *i >= b.len() || b[*i] != b'"' {
            return false;
        }
        *i += 1;
        while *i < b.len() {
            match b[*i] {
                b'"' => {
                    *i += 1;
                    return true;
                }
                0x5C => {
                    *i += 1;
                    if *i >= b.len() {
                        return false;
                    }
                    match b[*i] {
                        b'"' | 0x5C | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => *i += 1,
                        b'u' => {
                            *i += 1;
                            if *i + 4 > b.len()
                                || !b[*i..*i + 4].iter().all(|c| c.is_ascii_hexdigit())
                            {
                                return false;
                            }
                            *i += 4;
                        }
                        _ => return false,
                    }
                }
                c if c < 0x20 => return false,
                _ => *i += 1,
            }
        }
        false
    }
    if !value(b, &mut i) {
        return false;
    }
    ws(b, &mut i);
    i == b.len()
}

/// Ordered-map setter mirroring `obj[key] = value` on a preserve_order map:
/// existing keys keep their position, new keys append.
fn js_set(m: &mut Map<String, Value>, k: &str, v: Value) {
    m.insert(k.to_string(), v);
}

fn entropy_now(entropy: &Option<Value>) -> f64 {
    entropy
        .as_ref()
        .and_then(|e| js_prop_read(e, "now").ok().flatten())
        .map(js_number_value)
        .filter(|n| n.is_finite())
        // `Date.now()` fallback: pinned clock under `record`/`diff`/`gate
        // (`pinned.json` → `RUST_ANYTHING_NOW_MS`); real clock in production.
        .unwrap_or_else(pinned::now_ms)
}

static RESPONSES_CALL_ID_SEQ: AtomicU64 = AtomicU64::new(0);

/// Port of `normalizeResponsesInput` (`responsesApi.js:14`).
pub fn normalize_responses_input(input: Value) -> Result<Option<Value>, String> {
    fn placeholder() -> Value {
        let mut item = Map::new();
        js_set(&mut item, "type", Value::String("input_text".into()));
        js_set(&mut item, "text", val_of(&u16s("...")));
        let mut msg = Map::new();
        js_set(&mut msg, "type", Value::String("message".into()));
        js_set(&mut msg, "role", Value::String("user".into()));
        js_set(&mut msg, "content", Value::Array(vec![Value::Object(item)]));
        Value::Object(msg)
    }
    if js_typeof(&input) == "string" {
        let u = string_units_of(&input);
        let mut item = Map::new();
        js_set(&mut item, "type", Value::String("input_text".into()));
        // text = input.trim() === "" ? "..." : input — the ORIGINAL string
        let text = if js_trim_units(&u).is_empty() {
            val_of(&u16s("..."))
        } else {
            val_of(&u)
        };
        js_set(&mut item, "text", text);
        let mut msg = Map::new();
        js_set(&mut msg, "type", Value::String("message".into()));
        js_set(&mut msg, "role", Value::String("user".into()));
        js_set(&mut msg, "content", Value::Array(vec![Value::Object(item)]));
        return Ok(Some(Value::Array(vec![Value::Object(msg)])));
    }
    if let Value::Array(a) = &input {
        if a.is_empty() {
            return Ok(Some(Value::Array(vec![placeholder()])));
        }
        return Ok(Some(input));
    }
    Ok(None)
}

/// Port of `clampResponsesCallId` (`responsesApi.js:43`). `entropy.now` pins
/// `Date.now()`; absent it falls back to the OS clock. The per-process
/// sequence mirrors `responsesCallIdSeq`.
pub fn clamp_responses_call_id(id: Value, entropy: Option<Value>) -> Result<Value, String> {
    let is_str = js_typeof(&id) == "string";
    let units = if is_str {
        string_units_of(&id)
    } else {
        Vec::new()
    };
    if !is_str || units.is_empty() {
        let now = entropy_now(&entropy);
        let seq = RESPONSES_CALL_ID_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
        let s = format!("call_{}_{}", js_bridge::js::number_to_string(now), seq);
        return Ok(val_of(&u16s(&s)));
    }
    if units.len() > 64 {
        return Ok(val_of(&units[..64]));
    }
    Ok(val_of(&units))
}

/// JSON string literal quoting of UTF-16 units: `"`/`\` escaped, control
/// chars use short escapes where JS does, other <0x20 and lone surrogates
/// become `\uXXXX`.
fn json_quote_str(units: &[u16]) -> Vec<u16> {
    let mut out = Vec::with_capacity(units.len() + 2);
    out.push(0x22); // "
    let mut i = 0usize;
    while i < units.len() {
        let u = units[i];
        // valid surrogate pair → emit both raw (well-formed scalar)
        if (0xD800..=0xDBFF).contains(&u)
            && i + 1 < units.len()
            && (0xDC00..=0xDFFF).contains(&units[i + 1])
        {
            out.push(u);
            out.push(units[i + 1]);
            i += 2;
            continue;
        }
        match u {
            0x22 => out.extend_from_slice(&[0x5C, 0x22]),
            0x5C => out.extend_from_slice(&[0x5C, 0x5C]),
            0x08 => out.extend_from_slice(&[0x5C, b'b' as u16]),
            0x09 => out.extend_from_slice(&[0x5C, b't' as u16]),
            0x0A => out.extend_from_slice(&[0x5C, b'n' as u16]),
            0x0C => out.extend_from_slice(&[0x5C, b'f' as u16]),
            0x0D => out.extend_from_slice(&[0x5C, b'r' as u16]),
            c if c < 0x20 => {
                out.extend_from_slice(&[0x5C, b'u' as u16]);
                let h = format!("{:04x}", c);
                out.extend(h.encode_utf16());
            }
            // lone surrogate → \uXXXX escape (JSON.stringify behavior)
            c if (0xD800..=0xDFFF).contains(&c) => {
                out.extend_from_slice(&[0x5C, b'u' as u16]);
                let h = format!("{:04x}", c);
                out.extend(h.encode_utf16());
            }
            c => out.push(c),
        }
        i += 1;
    }
    out.push(0x22);
    out
}

/// `JSON.stringify` array body: elements that stringify to `undefined`
/// become `null`.
fn json_stringify_array(a: &[Value]) -> Result<Vec<u16>, String> {
    let mut inner = String::from("[");
    for (i, it) in a.iter().enumerate() {
        if i > 0 {
            inner.push(',');
        }
        match js_json_stringify(it)? {
            Some(s) => inner.push_str(&units_str(&s)),
            None => inner.push_str("null"),
        }
    }
    inner.push(']');
    Ok(u16s(&inner))
}

/// `JSON.stringify(value)` → Ok(Some(units)) | Ok(None) (undefined) |
/// Err (throw). Mirrors V8 semantics for the wire value domain.
fn js_json_stringify(v: &Value) -> Result<Option<Vec<u16>>, String> {
    match js_typeof(v) {
        "undefined" => Ok(None),
        "object" => {
            if v == &Value::Null {
                return Ok(Some(u16s("null")));
            }
            match marker(v) {
                Some(("$date", d)) => {
                    // Date.prototype.toJSON → toISOString or null
                    if let Some(s) = d.as_str() {
                        if s == "Invalid" {
                            return Ok(Some(u16s("null")));
                        }
                        return Ok(Some(json_quote_str(&u16s(s))));
                    }
                    Ok(Some(u16s("null")))
                }
                Some(("$map", _)) | Some(("$set", _)) => Ok(Some(u16s("{}"))),
                Some(("$bytes", arr)) | Some(("$buffer", arr)) => {
                    let is_buffer = marker(v).map(|m| m.0) == Some("$buffer");
                    if let Value::Array(items) = arr {
                        if is_buffer {
                            // Buffer → {"type":"Buffer","data":[...]}
                            let data = json_stringify_array(items)?;
                            let mut inner = String::from("{\"type\":\"Buffer\",\"data\":");
                            inner.push_str(&units_str(&data));
                            inner.push('}');
                            Ok(Some(u16s(&inner)))
                        } else {
                            // Uint8Array → {"0":b,...}
                            let mut inner = String::from("{");
                            for (i, it) in items.iter().enumerate() {
                                if i > 0 {
                                    inner.push(',');
                                }
                                inner.push('"');
                                inner.push_str(&i.to_string());
                                inner.push_str("\":");
                                match js_json_stringify(it)? {
                                    Some(s) => inner.push_str(&units_str(&s)),
                                    None => inner.push_str("null"),
                                }
                            }
                            inner.push('}');
                            Ok(Some(u16s(&inner)))
                        }
                    } else {
                        Ok(Some(u16s("{}")))
                    }
                }
                _ => {
                    if let Value::Array(a) = v {
                        return json_stringify_array(a).map(Some);
                    }
                    if let Value::Object(m) = v {
                        let mut parts: Vec<String> = Vec::new();
                        for (k, val) in m {
                            // JSON.stringify skips undefined-valued props
                            if js_typeof(val) == "undefined" {
                                continue;
                            }
                            let sv = js_json_stringify(val)?;
                            let Some(s) = sv else { continue };
                            let keyq = json_quote_str(&u16s(k));
                            let mut piece = units_str(&keyq);
                            piece.push(':');
                            piece.push_str(&units_str(&s));
                            parts.push(piece);
                        }
                        return Ok(Some(u16s(&format!("{{{}}}", parts.join(",")))));
                    }
                    Ok(Some(u16s("{}")))
                }
            }
        }
        "boolean" => Ok(Some(u16s(if v == &Value::Bool(true) {
            "true"
        } else {
            "false"
        }))),
        "number" => {
            let f = js_number_value(v);
            if !f.is_finite() {
                return Ok(Some(u16s("null")));
            }
            Ok(Some(u16s(&js_bridge::js::number_to_string(f))))
        }
        "string" => Ok(Some(json_quote_str(&string_units_of(v)))),
        "bigint" => Err("TypeError: Do not know how to serialize a BigInt".into()),
        _ => Err("TypeError: JSON.stringify failed".into()),
    }
}

/// Port of `coerceResponsesArguments` (`js/9router/open-sse/translator/formats/responsesApi.js:42`).
pub fn coerce_responses_arguments(value: Value) -> Result<Value, String> {
    // value === undefined || null || "" → "{}"
    if loose_nullish(&value)
        || (js_typeof(&value) == "string" && string_units_of(&value).is_empty())
    {
        return Ok(Value::String("{}".into()));
    }
    if js_typeof(&value) != "string" {
        return match js_json_stringify(&value) {
            Ok(Some(u)) => Ok(val_of(&u)),
            Ok(None) => Ok(js_bridge::js::undefined()),
            Err(_) => Ok(Value::String("{}".into())),
        };
    }
    let s = units_str(&string_units_of(&value));
    if json_parse_ok(&s) {
        return Ok(value);
    }
    Ok(Value::String("{}".into()))
}

/// Port of `coerceResponsesOutput` (`js/9router/open-sse/translator/formats/responsesApi.js:60`).
pub fn coerce_responses_output(value: Value) -> Result<Value, String> {
    if js_typeof(&value) == "string" {
        return Ok(value);
    }
    if loose_nullish(&value) {
        return Ok(Value::String(String::new()));
    }
    if let Value::Array(items) = &value {
        // value.map(c => { try { return c?.text ?? JSON.stringify(c) } catch { return String(c) } }).join("")
        let mut parts: Vec<Vec<u16>> = Vec::new();
        for c in items {
            // c?.text — optional chain: null/undefined → undefined
            let text_v = if loose_nullish(c) {
                None
            } else {
                js_prop_read(c, "text")?.cloned()
            };
            let elem: Option<Vec<u16>> = match text_v {
                Some(t) if !loose_nullish(&t) => Some(js_to_string_units(&t)?),
                _ => {
                    // JSON.stringify(c) — may return undefined or throw
                    match js_json_stringify(c) {
                        Ok(Some(u)) => Some(u),
                        Ok(None) => None, // undefined element → join ""
                        Err(_) => Some(js_to_string_units(c)?), // String(c)
                    }
                }
            };
            // join(""): null/undefined elements → ""
            parts.push(elem.unwrap_or_default());
        }
        let mut out = Vec::new();
        for p in &parts {
            out.extend(p.iter().copied());
        }
        return Ok(val_of(&out));
    }
    match js_json_stringify(&value) {
        Ok(Some(u)) => Ok(val_of(&u)),
        Ok(None) => Ok(js_bridge::js::undefined()),
        Err(_) => Ok(val_of(&js_to_string_units(&value)?)),
    }
}

/// Port of `convertResponsesApiFormat` (`js/9router/open-sse/translator/formats/responsesApi.js:84`).
pub fn convert_responses_api_format(body: Value) -> Result<Value, String> {
    // if (!body.input) return body — property read throws on null/undefined body
    let input_v = js_prop_read(&body, "input")?.cloned();
    let input_falsy = input_v.as_ref().map(|v| !js_truthy(v)).unwrap_or(true);
    if input_falsy {
        return Ok(body);
    }
    let Some(input_v) = input_v else {
        return Ok(body);
    };

    // const inputItems = normalizeResponsesInput(body.input); if (!inputItems) return body;
    let normalized = normalize_responses_input(input_v.clone())?;
    let Some(items_v) = normalized else {
        return Ok(body);
    };
    let Value::Array(items) = items_v else {
        return Ok(body);
    };

    // result = {...body}; result.messages = []
    // body is an object here (it had a truthy .input); spread clones own props.
    let mut result_map: Map<String, Value> = match &body {
        Value::Object(m) => m.clone(),
        Value::Array(a) => {
            // {...array} → index keys (unreachable for truthy .input, but faithful)
            let mut mm = Map::new();
            for (i, v) in a.iter().enumerate() {
                mm.insert(i.to_string(), v.clone());
            }
            mm
        }
        Value::String(s) => {
            // {...string} → index keys of UTF-16 units
            let mut mm = Map::new();
            for (i, u) in js_bridge::js::string_units(&Value::String(s.clone()))
                .unwrap_or_default()
                .iter()
                .enumerate()
            {
                mm.insert(i.to_string(), val_of(&[*u]));
            }
            mm
        }
        _ => Map::new(),
    };
    js_set(&mut result_map, "messages", Value::Array(Vec::new()));

    // if (body.instructions) push system message
    if let Ok(Some(ins)) = js_prop_read(&body, "instructions")
        && js_truthy(ins)
    {
        let mut sys = Map::new();
        js_set(&mut sys, "role", Value::String("system".into()));
        js_set(&mut sys, "content", ins.clone());
        if let Some(Value::Array(msgs)) = result_map.get_mut("messages") {
            msgs.push(Value::Object(sys));
        }
    }

    let mut current_assistant: Option<Value> = None;
    let mut pending_tool_results: Vec<Value> = Vec::new();

    for item in &items {
        // const itemType = item.type || (item.role ? "message" : null)
        // property reads throw on null/undefined items
        let t = js_prop_read(item, "type")?;
        let item_type: Value = match t {
            Some(tv) if js_truthy(tv) => tv.clone(),
            _ => {
                let r = js_prop_read(item, "role")?;
                if r.map(js_truthy).unwrap_or(false) {
                    Value::String("message".into())
                } else {
                    Value::Null
                }
            }
        };
        let is = |s: &str| item_type == Value::String(s.into());

        if is("message") {
            // flush assistant then pending tool results
            if let Some(a) = current_assistant.take() {
                push_msg(&mut result_map, a);
            }
            for tr in pending_tool_results.drain(..) {
                push_msg(&mut result_map, tr);
            }
            // content mapping
            let content_v = js_prop_read(item, "content")?.cloned();
            let content_out: Value = match content_v {
                Some(Value::Array(parts)) => {
                    let mut out = Vec::new();
                    for c in &parts {
                        let ct = js_prop_read(c, "type")?;
                        let ct_s = ct.and_then(|x| {
                            if js_typeof(x) == "string" {
                                js_bridge::js::string_units(x)
                            } else {
                                None
                            }
                        });
                        match ct_s.as_deref() {
                            Some(u) if u == u16s("input_text") || u == u16s("output_text") => {
                                let mut m = Map::new();
                                js_set(&mut m, "type", Value::String("text".into()));
                                js_set(
                                    &mut m,
                                    "text",
                                    js_prop_read(c, "text")?
                                        .cloned()
                                        .unwrap_or_else(js_bridge::js::undefined),
                                );
                                out.push(Value::Object(m));
                            }
                            Some(u) if u == u16s("input_image") => {
                                // url = c.image_url || c.file_id || ""
                                let iu = js_prop_read(c, "image_url")?;
                                let iu = match iu {
                                    Some(v) if js_truthy(v) => v.clone(),
                                    _ => {
                                        let fu = js_prop_read(c, "file_id")?;
                                        match fu {
                                            Some(v) if js_truthy(v) => v.clone(),
                                            _ => Value::String(String::new()),
                                        }
                                    }
                                };
                                let det = js_prop_read(c, "detail")?;
                                let det = match det {
                                    Some(v) if js_truthy(v) => v.clone(),
                                    _ => Value::String("auto".into()),
                                };
                                let mut iu_m = Map::new();
                                js_set(&mut iu_m, "url", iu);
                                js_set(&mut iu_m, "detail", det);
                                let mut m = Map::new();
                                js_set(&mut m, "type", Value::String("image_url".into()));
                                js_set(&mut m, "image_url", Value::Object(iu_m));
                                out.push(Value::Object(m));
                            }
                            _ => out.push(c.clone()),
                        }
                    }
                    Value::Array(out)
                }
                other => other.unwrap_or_else(js_bridge::js::undefined),
            };
            let mut msg = Map::new();
            js_set(
                &mut msg,
                "role",
                js_prop_read(item, "role")?
                    .cloned()
                    .unwrap_or_else(js_bridge::js::undefined),
            );
            js_set(&mut msg, "content", content_out);
            push_msg(&mut result_map, Value::Object(msg));
        } else if is("function_call") {
            if current_assistant.is_none() {
                let mut am = Map::new();
                js_set(&mut am, "role", Value::String("assistant".into()));
                js_set(&mut am, "content", Value::Null);
                js_set(&mut am, "tool_calls", Value::Array(Vec::new()));
                current_assistant = Some(Value::Object(am));
            }
            // skip nameless: !item.name || typeof !== "string" || trim === ""
            let name_v = js_prop_read(item, "name")?;
            let name_ok = match name_v {
                Some(n) if js_typeof(n) == "string" => {
                    !js_trim_units(&string_units_of(n)).is_empty()
                }
                _ => false,
            };
            if !name_ok {
                continue;
            }
            let mut f = Map::new();
            if let Some(n) = name_v {
                js_set(&mut f, "name", n.clone());
            }
            js_set(
                &mut f,
                "arguments",
                js_prop_read(item, "arguments")?
                    .cloned()
                    .unwrap_or_else(js_bridge::js::undefined),
            );
            let mut tc = Map::new();
            js_set(
                &mut tc,
                "id",
                js_prop_read(item, "call_id")?
                    .cloned()
                    .unwrap_or_else(js_bridge::js::undefined),
            );
            js_set(&mut tc, "type", Value::String("function".into()));
            js_set(&mut tc, "function", Value::Object(f));
            if let Some(Value::Object(am)) = current_assistant.as_mut()
                && let Some(Value::Array(calls)) = am.get_mut("tool_calls")
            {
                calls.push(Value::Object(tc));
            }
        } else if is("function_call_output") {
            if let Some(a) = current_assistant.take() {
                push_msg(&mut result_map, a);
            }
            let out_v = js_prop_read(item, "output")?.cloned();
            let content = match out_v {
                Some(o) if js_typeof(&o) == "string" => o,
                Some(o) => match js_json_stringify(&o) {
                    Ok(Some(u)) => val_of(&u),
                    Ok(None) => js_bridge::js::undefined(),
                    Err(e) => return Err(e),
                },
                None => js_bridge::js::undefined(), // JSON.stringify(undefined) → undefined
            };
            let mut tr = Map::new();
            js_set(&mut tr, "role", Value::String("tool".into()));
            js_set(
                &mut tr,
                "tool_call_id",
                js_prop_read(item, "call_id")?
                    .cloned()
                    .unwrap_or_else(js_bridge::js::undefined),
            );
            js_set(&mut tr, "content", content);
            pending_tool_results.push(Value::Object(tr));
        } else if is("reasoning") {
            continue;
        }
        // other itemTypes fall through (skipped)
    }

    if let Some(a) = current_assistant.take() {
        push_msg(&mut result_map, a);
    }
    for tr in pending_tool_results {
        push_msg(&mut result_map, tr);
    }

    // delete result.input/instructions/include/prompt_cache_key/store/reasoning
    for k in [
        "input",
        "instructions",
        "include",
        "prompt_cache_key",
        "store",
        "reasoning",
    ] {
        result_map.shift_remove(k);
    }
    Ok(Value::Object(result_map))
}

fn push_msg(result_map: &mut Map<String, Value>, msg: Value) {
    if let Some(Value::Array(msgs)) = result_map.get_mut("messages") {
        msgs.push(msg);
    }
}
