//! The Rust port of `src/lib/network/`.
//!
//! Ported (pure): `sha1Hex`, `sha256Hex`, `crc32`, `buildRelayFunctionZip`,
//! `buildIndexFile`, `buildRelayUrl`, `netlifyHeaders` — the Netlify relay
//! bundle/digest helpers plus the two hash functions.
//!
//! js_only (see rust-anything.json): `pickProxyPoolId` (module-level
//! `rotateState` Map + `Math.random`), `testProxyUrl` (undici ProxyAgent
//! fetch), `resolveConnectionProxyConfig` (DB + console), `buildStoredZip`
//! (`instanceof Uint8Array` — its logic is inlined privately for
//! `buildRelayFunctionZip`), `pollDeployReady` (fetch + timers +
//! injectable fetchImpl), `applyOutboundProxyEnv` / `ensureOutboundProxyInitialized`
//! (process.env mutation).

#![forbid(unsafe_code)]

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::sync::LazyLock;

const NETLIFY_RELAY_FUNCTION_CODE: &str = "exports.handler = async (event) => {\n  const headers = {};\n  for (const [k, v] of Object.entries(event.headers || {})) {\n    headers[k.toLowerCase()] = v;\n  }\n\n  const target = headers[\"x-relay-target\"];\n  const relayPath = headers[\"x-relay-path\"] || \"/\";\n\n  if (!target) {\n    return {\n      statusCode: 400,\n      headers: { \"content-type\": \"application/json\" },\n      body: JSON.stringify({ error: \"Missing x-relay-target header\" }),\n    };\n  }\n\n  const targetUrl = target.replace(/\\/$/, \"\") + relayPath;\n  const forwardHeaders = { ...event.headers };\n  for (const k of Object.keys(forwardHeaders)) {\n    const lower = k.toLowerCase();\n    if (lower === \"x-relay-target\" || lower === \"x-relay-path\" || lower === \"host\") {\n      delete forwardHeaders[k];\n    }\n  }\n\n  try {\n    const upstream = await fetch(targetUrl, {\n      method: event.httpMethod,\n      headers: forwardHeaders,\n      body: event.httpMethod !== \"GET\" && event.httpMethod !== \"HEAD\" && event.body\n        ? event.isBase64Encoded\n          ? Buffer.from(event.body, \"base64\")\n          : event.body\n        : undefined,\n    });\n    // Lambda response body must be a string: returning the stream object\n    // fails with cannot-unmarshal-object-into-Go-struct-field (live 502).\n    // So buffer here: text for API payloads (JSON/SSE), base64 for binary.\n    // Tradeoff vs the other relays: SSE arrives buffered, stays valid SSE.\n    const responseHeaders = {};\n    upstream.headers.forEach((value, key) => {\n      responseHeaders[key] = value;\n    });\n    const contentType = upstream.headers.get(\"content-type\") || \"\";\n    const isText = new RegExp(\"^(text/|[^;]*json|[^;]*event-stream|[^;]*javascript|[^;]*xml|[^;]*urlencoded)\", \"i\").test(contentType);\n    const rawBody = await upstream.arrayBuffer();\n    const responseBody = isText\n      ? Buffer.from(rawBody).toString(\"utf8\")\n      : Buffer.from(rawBody).toString(\"base64\");\n    return {\n      statusCode: upstream.status,\n      headers: responseHeaders,\n      body: responseBody,\n      isBase64Encoded: !isText,\n    };\n  } catch (error) {\n    return {\n      statusCode: 502,\n      headers: { \"content-type\": \"application/json\" },\n      body: JSON.stringify({ error: error.message || \"Relay fetch failed\" }),\n    };\n  }\n};\n";
const NETLIFY_INDEX_HTML: &str = "<!doctype html>\n<html><head><meta charset=\"utf-8\"><title>9Router Relay</title></head>\n<body><p>9Router relay function lives at <code>/.netlify/functions/relay</code>.</p></body></html>\n";
const NETLIFY_FUNCTION_NAME: &str = "relay";
const NETLIFY_FUNCTION_PATH: &str = "/.netlify/functions/relay";

// ---- JS value semantics -------------------------------------------------------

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
            } else if js_bridge::js::is_undefined(v) {
                "undefined"
            } else {
                "object"
            }
        }
    }
}

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn is_nullish(v: &Value) -> bool {
    v.is_null() || is_undef(v)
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

/// `obj.key` read that never throws: nullish/primitive → miss.
fn safe_prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

fn u16s(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// `String(v)` / template `${v}` for the JSON-representable subset, as UTF-16
/// units so lone surrogates survive.
fn js_to_string_units(v: &Value) -> Vec<u16> {
    match js_typeof(v) {
        "undefined" => u16s("undefined"),
        "object" => {
            if v.is_null() {
                u16s("null")
            } else if let Some(units) = js_bridge::js::string_units(v) {
                units
            } else if marker(v, "$date").is_some() {
                js_date_to_string_units(v)
            } else if marker(v, "$map").is_some() {
                u16s("[object Map]")
            } else if marker(v, "$set").is_some() {
                u16s("[object Set]")
            } else if let Some(b) = marker(v, "$bigint").and_then(|b| b.as_str()) {
                u16s(b)
            } else if marker(v, "$bytes").is_some() || marker(v, "$buffer").is_some() {
                // TypedArray#toString → Array#join(",") of the byte values.
                let bytes = marker(v, "$bytes")
                    .or_else(|| marker(v, "$buffer"))
                    .and_then(|b| b.as_array())
                    .cloned()
                    .unwrap_or_default();
                let parts: Vec<String> = bytes
                    .iter()
                    .map(|b| {
                        js_bridge::js::as_number(b)
                            .map(|n| {
                                if !n.is_finite() {
                                    "NaN".to_string()
                                } else {
                                    n.trunc().rem_euclid(256.0).to_string()
                                }
                            })
                            .unwrap_or_else(|| "NaN".to_string())
                    })
                    .collect();
                // join skips nothing for numbers; NaN → "NaN".
                u16s(&parts.join(","))
            } else {
                match v {
                    Value::Array(items) => {
                        // Array#toString = join(",") — null/undefined elements → "".
                        let mut out = String::new();
                        for (i, x) in items.iter().enumerate() {
                            if i > 0 {
                                out.push(',');
                            }
                            if !is_nullish(x) && !is_undef(x) {
                                let u = js_to_string_units(x);
                                out.push_str(&String::from_utf16_lossy(&u));
                            }
                        }
                        u16s(&out)
                    }
                    Value::Object(_) => u16s("[object Object]"),
                    _ => Vec::new(),
                }
            }
        }
        "number" => u16s(&js_bridge::js::number_to_string(
            js_bridge::js::as_number(v).unwrap_or(f64::NAN),
        )),
        "boolean" => u16s(if matches!(v, Value::Bool(true)) {
            "true"
        } else {
            "false"
        }),
        "string" => js_bridge::js::string_units(v).unwrap_or_default(),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .map(u16s)
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// `Date#toString` for a `$date` marker: the marker stores `toISOString()`
/// (or "Invalid"); V8 prints the UTC form `GMT+0000 (Coordinated Universal
/// Time)` — matching the fleet's other ports (local-TZ divergence is a
/// documented approximation shared by claude-to-openai et al.).
fn js_date_to_string_units(v: &Value) -> Vec<u16> {
    if let Some(("$date", d)) = marker_pair(v)
        && let Some(s) = d.as_str()
    {
        if s == "Invalid" {
            return u16s("Invalid Date");
        }
        return u16s(&v8_date_to_string_utc(s));
    }
    u16s("Invalid Date")
}

fn marker_pair(v: &Value) -> Option<(&str, &Value)> {
    let o = v.as_object()?;
    if o.len() != 1 {
        return None;
    }
    let (k, val) = o.iter().next()?;
    Some((k.as_str(), val))
}

fn v8_date_to_string_utc(iso: &str) -> String {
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
    // recorded-literal: JS ToNumber accepts the caller-spelled literals
    // "Infinity"/"+Infinity"/"-Infinity"; they are input vocabulary, not output.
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

/// `Date.parse`-free `ToNumber($date)` — the marker stores an ISO string;
/// V8 parses it as a date and `valueOf` yields epoch ms. Only the strict ISO
/// subset `toISOString()` can emit is handled; anything else → NaN (the JS
/// original would run full Date.parse — approximation, documented).
fn js_date_to_number(v: &Value) -> f64 {
    if let Some(("$date", d)) = marker_pair(v)
        && let Some(s) = d.as_str()
    {
        if s == "Invalid" {
            return f64::NAN;
        }
        return iso_to_epoch_ms(s).unwrap_or(f64::NAN);
    }
    f64::NAN
}

fn iso_to_epoch_ms(iso: &str) -> Option<f64> {
    let b = iso.as_bytes();
    if b.len() < 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let y: i64 = iso.get(0..4)?.parse().ok()?;
    let mo: i64 = iso.get(5..7)?.parse().ok()?;
    let d: i64 = iso.get(8..10)?.parse().ok()?;
    let h: i64 = iso.get(11..13)?.parse().ok()?;
    let mi: i64 = iso.get(14..16)?.parse().ok()?;
    let se: i64 = iso.get(17..19)?.parse().ok()?;
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 60 {
        return None;
    }
    let days = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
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
    days_since_epoch += d - 1;
    Some(((days_since_epoch * 24 + h) * 60 + mi) as f64 * 60_000.0 + se as f64 * 1000.0)
}

/// JS `ToNumber(v)` for the JSON-representable subset (objects go through
/// ToPrimitive → string → number, matching plain-object `valueOf`/`toString`).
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
            } else if marker(v, "$date").is_some() {
                js_date_to_number(v)
            } else if marker(v, "$bigint").is_some() {
                // ToNumber(BigInt) throws — but `^`/`<` paths surface it as
                // TypeError; js_to_number callers treat NaN. Kept NaN here;
                // the crc32 element path checks bigint separately.
                f64::NAN
            } else {
                js_str_to_number(&String::from_utf16_lossy(&js_to_string_units(v)))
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
        "bigint" => f64::NAN,
        _ => f64::NAN,
    }
}

/// `ToInt32` bit pattern (u32) of a value inside a bitwise `^`/`&`.
/// BigInt operands throw `TypeError: Cannot convert a BigInt value to a number`.
fn to_int32_bits(v: &Value) -> Result<u32, String> {
    if js_typeof(v) == "bigint" {
        return Err("TypeError: Cannot convert a BigInt value to a number".to_string());
    }
    let n = js_to_number(v);
    if n.is_nan() {
        return Ok(0);
    }
    Ok(n.trunc().rem_euclid(4_294_967_296.0) as u32)
}

// ---- crypto ------------------------------------------------------------------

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

fn crc32_step(crc: u32, v: u32) -> u32 {
    CRC32_TABLE[((crc ^ v) & 0xff) as usize] ^ (crc >> 8)
}

fn crc32_bytes(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &b in data {
        crc = crc32_step(crc, b as u32);
    }
    crc ^ 0xffff_ffff
}

fn sha1_bytes(data: &[u8]) -> [u8; 20] {
    // SHA-1 (FIPS 180-4) — `crypto.createHash("sha1")`.
    let mut h: [u32; 5] = [
        0x6745_2301,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5a82_7999u32),
                20..=39 => (b ^ c ^ d, 0x6ed9_eba1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdc),
                _ => (b ^ c ^ d, 0xca62_c1d6),
            };
            let tmp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = tmp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn sha256_hex_bytes(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    hex_lower(&h.finalize())
}

/// `crypto.createHash(alg).update(data)` — `data` must be a string,
/// Uint8Array (`$bytes`) or Buffer (`$buffer`); anything else is the Node
/// `ERR_INVALID_ARG_TYPE` TypeError.
fn hash_update_bytes(v: &Value) -> Result<Vec<u8>, String> {
    match js_typeof(v) {
        "string" => {
            let units = js_bridge::js::string_units(v).unwrap_or_default();
            // Node encodes utf8; lone surrogates become U+FFFD — same as
            // String::from_utf16_lossy.
            Ok(String::from_utf16_lossy(&units).into_bytes())
        }
        "object" => {
            if let Some(arr) = marker(v, "$bytes").or_else(|| marker(v, "$buffer")) {
                let items = arr.as_array().cloned().unwrap_or_default();
                Ok(items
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
                    })
                    .collect())
            } else {
                Err(
                    "TypeError: The \"data\" argument must be of type string or an instance of Buffer, TypedArray, or DataView"
                        .to_string(),
                )
            }
        }
        _ => Err(
            "TypeError: The \"data\" argument must be of type string or an instance of Buffer, TypedArray, or DataView"
                .to_string(),
        ),
    }
}

// ---- stored ZIP writer (private port of buildStoredZip) ------------------------

fn build_stored_zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    let mut offset: u32 = 0;
    for (name, content) in files {
        let name_bytes = name.as_bytes();
        let crc = crc32_bytes(content);
        let size = content.len() as u32;

        // Local file header (30 bytes) — DataView zero-init, LE writes.
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 flag
        out.extend_from_slice(&0u16.to_le_bytes()); // method: stored
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(content);

        // Central directory header (46 bytes).
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // version made by
        central.extend_from_slice(&0u16.to_le_bytes()); // version needed
        central.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 flag
        central.extend_from_slice(&0u16.to_le_bytes()); // method: stored
        central.extend_from_slice(&0u16.to_le_bytes()); // mod time
        central.extend_from_slice(&0u16.to_le_bytes()); // mod date
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // extra len
        central.extend_from_slice(&0u16.to_le_bytes()); // comment len
        central.extend_from_slice(&0u16.to_le_bytes()); // disk start
        central.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);

        offset += 30 + name_bytes.len() as u32 + size;
    }

    let central_start = offset;
    let central_size = central.len() as u32;
    out.extend_from_slice(&central);
    // End of central directory (22 bytes).
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // disk
    out.extend_from_slice(&0u16.to_le_bytes()); // cd disk
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&central_size.to_le_bytes());
    out.extend_from_slice(&central_start.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // comment len
    out
}

fn bytes_value(v: &[u8], buffer: bool) -> Value {
    let arr: Vec<u64> = v.iter().map(|b| *b as u64).collect();
    if buffer {
        serde_json::json!({ "$buffer": arr })
    } else {
        serde_json::json!({ "$bytes": arr })
    }
}

// ---- ported exports ------------------------------------------------------------

/// Port of `sha1Hex` (`src/lib/network/netlifyRelay.js:98`).
pub fn sha1_hex(bytes: Value) -> Result<Value, String> {
    let data = hash_update_bytes(&bytes)?;
    Ok(Value::String(hex_lower(&sha1_bytes(&data))))
}

/// Port of `sha256Hex` (`src/lib/network/netlifyRelay.js:102`).
pub fn sha256_hex(bytes: Value) -> Result<Value, String> {
    let data = hash_update_bytes(&bytes)?;
    Ok(Value::String(sha256_hex_bytes(&data)))
}

/// Port of `crc32` (`src/lib/network/netlifyRelay.js:119`).
pub fn crc32(bytes: Value) -> Result<Value, String> {
    // `bytes.length` — nullish receivers throw the V8 TypeError.
    if bytes.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'length')".to_string());
    }
    if is_undef(&bytes) {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'length')".to_string(),
        );
    }

    // `bytes.length` as a JS number; missing/NaN → the `i < len` test is
    // false for every i, so the loop body never runs.
    let len: f64 = match js_typeof(&bytes) {
        "string" => js_bridge::js::string_units(&bytes)
            .map(|u| u.len() as f64)
            .unwrap_or(0.0),
        "object" => {
            if let Some(arr) = marker(&bytes, "$bytes").or_else(|| marker(&bytes, "$buffer")) {
                arr.as_array().map(|a| a.len() as f64).unwrap_or(0.0)
            } else if let Value::Array(items) = &bytes {
                items.len() as f64
            } else {
                safe_prop(&bytes, "length")
                    .map(js_to_number)
                    .unwrap_or(f64::NAN)
            }
        }
        _ => f64::NAN, // primitives: `.length` is undefined → loop skipped
    };

    let mut crc = 0xffff_ffffu32;
    let mut i = 0u64;
    // `i < bytes.length` — JS compares number < ToNumber(length).
    while (i as f64) < len {
        let elem = element_at(&bytes, i as usize);
        let bits = to_int32_bits(&elem)?;
        crc = crc32_step(crc, bits);
        i += 1;
        if i > (1u64 << 53) {
            // JS would keep going; inputs this large cannot be recorded
            // anyway. Guard against a hang on absurd `length` values.
            break;
        }
    }
    Ok(js_bridge::js::number((crc ^ 0xffff_ffff) as f64))
}

/// `bytes[i]` element read for the crc32 loop.
fn element_at(bytes: &Value, i: usize) -> Value {
    match js_typeof(bytes) {
        "string" => {
            // `s[i]` is a one-code-unit string; ToInt32 of it is the digit
            // for '0'..'9' and 0 for everything else (NaN → 0, ws → 0).
            let units = js_bridge::js::string_units(bytes).unwrap_or_default();
            match units.get(i) {
                Some(u) if (0x30..=0x39).contains(u) => Value::from((*u - 0x30) as u64),
                _ => Value::from(0u64),
            }
        }
        "object" => {
            if let Some(arr) = marker(bytes, "$bytes").or_else(|| marker(bytes, "$buffer")) {
                arr.as_array()
                    .and_then(|a| a.get(i).cloned())
                    .unwrap_or_else(is_undef_value)
            } else if let Value::Array(items) = bytes {
                items.get(i).cloned().unwrap_or_else(is_undef_value)
            } else {
                safe_prop(bytes, &i.to_string())
                    .cloned()
                    .unwrap_or_else(is_undef_value)
            }
        }
        _ => is_undef_value(),
    }
}

fn is_undef_value() -> Value {
    js_bridge::js::undefined()
}

/// Port of `buildRelayFunctionZip` (`src/lib/network/netlifyRelay.js:176`).
pub fn build_relay_function_zip() -> Result<Value, String> {
    let content = NETLIFY_RELAY_FUNCTION_CODE.as_bytes();
    let name = format!("{NETLIFY_FUNCTION_NAME}.js");
    let zip = build_stored_zip(&[(name.as_str(), content)]);
    let sha = sha256_hex_bytes(&zip);
    Ok(serde_json::json!({
        "zip": bytes_value(&zip, true),
        "sha256": sha,
    }))
}

/// Port of `buildIndexFile` (`src/lib/network/netlifyRelay.js:182`).
pub fn build_index_file() -> Result<Value, String> {
    let content = NETLIFY_INDEX_HTML.as_bytes();
    Ok(serde_json::json!({
        "content": bytes_value(content, false),
        "sha1": hex_lower(&sha1_bytes(content)),
    }))
}

/// Port of `buildRelayUrl` (`src/lib/network/netlifyRelay.js:187`).
pub fn build_relay_url(site_url: Value) -> Result<Value, String> {
    // `${String(siteUrl || "").replace(/\/$/, "")}${NETLIFY_FUNCTION_PATH}`
    let mut units: Vec<u16> = if js_truthy(&site_url) {
        js_to_string_units(&site_url)
    } else {
        Vec::new()
    };
    if units.last() == Some(&0x2f) {
        units.pop(); // one trailing '/'
    }
    units.extend(u16s(NETLIFY_FUNCTION_PATH));
    Ok(js_bridge::js::utf16_string(&units))
}

/// Port of `netlifyHeaders` (`src/lib/network/netlifyRelay.js:191`).
pub fn netlify_headers(token: Value) -> Result<Value, String> {
    let mut auth = u16s("Bearer ");
    auth.extend(js_to_string_units(&token));
    let mut map = serde_json::Map::new();
    map.insert("Authorization".to_string(), js_bridge::js::utf16_string(&auth));
    map.insert(
        "User-Agent".to_string(),
        Value::String("9Router".to_string()),
    );
    Ok(Value::Object(map))
}
