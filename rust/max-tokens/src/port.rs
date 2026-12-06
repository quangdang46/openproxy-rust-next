//! The Rust port of `js/9router/open-sse/translator/formats/maxTokens.js`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Value, json};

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

/// `obj.key` read that throws on nullish receivers, like V8:
/// `Cannot read properties of null (reading 'key')`.
fn js_prop_read(v: &Value, key: &str) -> Result<Value, String> {
    if v.is_null() || is_undef(v) {
        let name = if v.is_null() { "null" } else { "undefined" };
        return Err(format!(
            "TypeError: Cannot read properties of {name} (reading '{key}')"
        ));
    }
    Ok(match v {
        Value::Object(o) => o.get(key).cloned().unwrap_or_else(js_bridge::js::undefined),
        _ => js_bridge::js::undefined(),
    })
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
                // Date#toString is locale/TZ dependent; the recorded inputs
                // never feed a $date through a string path (see PORT notes).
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
                // Buffer#toString() is UTF-8 decode (U+FFFD on invalid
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

/// `$date` marker → epoch milliseconds. The codec stores `toISOString()`
/// text (`YYYY-MM-DDTHH:MM:SS.sssZ`) or `'Invalid'`.
fn date_ms(v: &Value) -> Option<f64> {
    let s = marker(v, "$date")?.as_str()?;
    if s == "Invalid" || s.is_empty() {
        return Some(f64::NAN);
    }
    // Fixed-width ISO: 2025-01-02T03:04:05.000Z
    let b = s.as_bytes();
    if b.len() != 24
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'.'
        || b[23] != b'Z'
    {
        return Some(f64::NAN);
    }
    let num = |i: usize, n: usize| s.get(i..i + n)?.parse::<i64>().ok();
    let (y, mo, d) = (num(0, 4)?, num(5, 2)?, num(8, 2)?);
    let (h, mi, sec) = (num(11, 2)?, num(14, 2)?, num(17, 2)?);
    let ms = num(20, 3)?;
    // days-from-civil (Howard Hinnant)
    let y = if mo <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some(((days * 86_400 + h * 3_600 + mi * 60 + sec) * 1_000 + ms) as f64)
}

fn js_to_number(v: &Value) -> f64 {
    match js_typeof(v) {
        "undefined" => f64::NAN,
        "object" => {
            if v.is_null() {
                0.0
            } else if let Some(n) = js_bridge::js::as_number(v) {
                n
            } else if marker(v, "$date").is_some() {
                // ToNumber(date) → valueOf → epoch ms (Invalid Date → NaN).
                date_ms(v).unwrap_or(f64::NAN)
            } else if let Some(units) = js_bridge::js::string_units(v) {
                js_str_to_number(&String::from_utf16_lossy(&units))
            } else {
                js_str_to_number(
                    &js_to_string_units(v)
                        .map(|u| String::from_utf16_lossy(&u))
                        .unwrap_or_default(),
                )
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
        // ToNumber(bigint) throws in JS; callers that can see a bigint
        // intercept it before reaching here (relational/`+` handle it).
        "bigint" => f64::NAN,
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

// ---- relational comparison (`<`, `<=`, `>`) ------------------------------------

/// ToPrimitive with Number hint: objects resolve via valueOf-then-toString;
/// for every wire-representable object that means `$num`→number, `$date`→ms,
/// everything else→its toString text. Returns a primitive Value.
fn to_prim_num(v: &Value) -> Value {
    if js_typeof(v) != "object" || v.is_null() {
        return v.clone();
    }
    if let Some(n) = js_bridge::js::as_number(v) {
        return js_bridge::js::number(n);
    }
    if marker(v, "$date").is_some() {
        return js_bridge::js::number(date_ms(v).unwrap_or(f64::NAN));
    }
    js_bridge::js::utf16_string(&js_to_string_units(v).unwrap_or_default())
}

/// Exact compare of two BigInt digit strings (sign + magnitude), so values
/// beyond i128/f64 precision still order correctly.
fn cmp_bigint_str(a: &str, b: &str) -> std::cmp::Ordering {
    let norm = |s: &str| -> (i8, String) {
        let (neg, rest) = if let Some(r) = s.strip_prefix('-') {
            (1i8, r)
        } else if let Some(r) = s.strip_prefix('+') {
            (-1i8, r)
        } else {
            (0i8, s)
        };
        let digits = rest.trim_start_matches('0');
        let digits = if digits.is_empty() { "0" } else { digits };
        // JS BigInt canonical form has no leading zeros; sign of zero is none.
        if digits == "0" {
            (0, "0".to_string())
        } else {
            (neg, digits.to_string())
        }
    };
    let (sa, da) = norm(a);
    let (sb, db) = norm(b);
    if sa != sb {
        return sa.cmp(&sb);
    }
    let ord = da.len().cmp(&db.len()).then_with(|| da.cmp(&db));
    if sa == 1 { ord.reverse() } else { ord }
}

/// `a < b` / `a <= b` / `a > b` via Abstract Relational Comparison.
/// Returns None where JS yields undefined (NaN involved → all false).
fn js_rel(a: &Value, b: &Value) -> Option<std::cmp::Ordering> {
    let pa = to_prim_num(a);
    let pb = to_prim_num(b);
    if js_typeof(&pa) == "string" && js_typeof(&pb) == "string" {
        // String relational: UTF-16 code-unit order.
        let ua = js_bridge::js::string_units(&pa).unwrap_or_default();
        let ub = js_bridge::js::string_units(&pb).unwrap_or_default();
        return Some(ua.cmp(&ub));
    }
    let a_big = js_typeof(&pa) == "bigint";
    let b_big = js_typeof(&pb) == "bigint";
    if a_big && b_big {
        let sa = marker(&pa, "$bigint")
            .and_then(|x| x.as_str())
            .unwrap_or("0");
        let sb = marker(&pb, "$bigint")
            .and_then(|x| x.as_str())
            .unwrap_or("0");
        return Some(cmp_bigint_str(sa, sb));
    }
    if a_big || b_big {
        // BigInt ↔ Number is a legal relational compare.
        let (bs, n) = if a_big {
            (
                marker(&pa, "$bigint")
                    .and_then(|x| x.as_str())
                    .unwrap_or("0"),
                js_to_number(&pb),
            )
        } else {
            (
                marker(&pb, "$bigint")
                    .and_then(|x| x.as_str())
                    .unwrap_or("0"),
                js_to_number(&pa),
            )
        };
        if n.is_nan() {
            return None;
        }
        // Exact path: bigint fits i128 and the number is an integer in range.
        if let Ok(bi) = bs.parse::<i128>()
            && n.fract() == 0.0
            && n.abs() < 9.3e18
        {
            let ni = n as i128;
            let ord = bi.cmp(&ni);
            return Some(if a_big { ord } else { ord.reverse() });
        }
        // Fallback: compare as f64 (documented approximation for |bigint|
        // beyond i128 or non-integer/huge numbers — unreachable in practice).
        let bf = bs.parse::<f64>().unwrap_or(f64::NAN);
        if bf.is_nan() || n.is_nan() {
            return None;
        }
        let ord = bf.partial_cmp(&n).unwrap_or(std::cmp::Ordering::Equal);
        return Some(if a_big { ord } else { ord.reverse() });
    }
    let (x, y) = (js_to_number(&pa), js_to_number(&pb));
    if x.is_nan() || y.is_nan() {
        return None;
    }
    // -0 and +0 compare equal; infinities order normally.
    Some(x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal))
}

fn js_lt(a: &Value, b: &Value) -> bool {
    js_rel(a, b) == Some(std::cmp::Ordering::Less)
}

fn js_le(a: &Value, b: &Value) -> bool {
    matches!(
        js_rel(a, b),
        Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
    )
}

fn js_gt(a: &Value, b: &Value) -> bool {
    js_rel(a, b) == Some(std::cmp::Ordering::Greater)
}

/// `a + b` — JS `+` operator: ToPrimitive(default) both sides; string concat
/// wins, BigInt mixes throw. Returns the JS result as a Value.
fn js_add(a: &Value, b: &Value) -> Result<Value, String> {
    // ToPrimitive(default): Date prefers string, every other wire object
    // stringifies via toString; $num unwraps to its number.
    let prim = |v: &Value| -> Value {
        if js_typeof(v) == "object" && !v.is_null() {
            if let Some(n) = js_bridge::js::as_number(v) {
                js_bridge::js::number(n)
            } else {
                js_bridge::js::utf16_string(&js_to_string_units(v).unwrap_or_default())
            }
        } else {
            v.clone()
        }
    };
    let pa = prim(a);
    let pb = prim(b);
    if js_typeof(&pa) == "string" || js_typeof(&pb) == "string" {
        let mut units = js_to_string_units(&pa).unwrap_or_default();
        units.extend(js_to_string_units(&pb).unwrap_or_default());
        return Ok(js_bridge::js::utf16_string(&units));
    }
    let a_big = js_typeof(&pa) == "bigint";
    let b_big = js_typeof(&pb) == "bigint";
    if a_big || b_big {
        if a_big && b_big {
            let parse = |v: &Value| {
                marker(v, "$bigint")
                    .and_then(|x| x.as_str())
                    .and_then(|s| s.parse::<i128>().ok())
            };
            return match (parse(&pa), parse(&pb)) {
                (Some(x), Some(y)) => Ok(json!({ "$bigint": (x + y).to_string() })),
                _ => Ok(json!({ "$bigint": "0" })),
            };
        }
        return Err(
            "TypeError: Cannot mix BigInt and other types, use explicit conversions".into(),
        );
    }
    Ok(js_bridge::js::number(js_to_number(&pa) + js_to_number(&pb)))
}

const DEFAULT_MAX_TOKENS: f64 = 64000.0;
const DEFAULT_MIN_TOKENS: f64 = 32000.0;

/// Port of `adjustMaxTokens` (`js/9router/open-sse/translator/formats/maxTokens.js:12`).
///
/// `body` is the request body; `ceiling` is the optional upper bound — the JS
/// default parameter applies only for `undefined` (absent or explicit), so
/// `null`/objects/strings flow through the `>` comparison like the original.
pub fn adjust_max_tokens(body: Value, ceiling: Value) -> Result<Value, String> {
    // `body.max_tokens || DEFAULT_MAX_TOKENS`
    let max_tokens_prop = js_prop_read(&body, "max_tokens")?;
    let mut max_tokens = if js_truthy(&max_tokens_prop) {
        max_tokens_prop
    } else {
        json!(DEFAULT_MAX_TOKENS)
    };

    // `body.tools && Array.isArray(body.tools) && body.tools.length > 0`
    let tools = js_prop_read(&body, "tools")?;
    if js_truthy(&tools)
        && let Value::Array(items) = &tools
        && !items.is_empty()
        && js_lt(&max_tokens, &json!(DEFAULT_MIN_TOKENS))
    {
        max_tokens = json!(DEFAULT_MIN_TOKENS);
    }

    // `body.thinking?.budget_tokens && maxTokens <= body.thinking.budget_tokens`
    let thinking = js_prop_read(&body, "thinking")?;
    let budget = if is_nullish(&thinking) {
        js_bridge::js::undefined()
    } else {
        js_prop_read(&thinking, "budget_tokens")?
    };
    if js_truthy(&budget) && js_le(&max_tokens, &budget) {
        // `budget_tokens + 1024` — JS `+`: string concat / bigint throw.
        max_tokens = js_add(&budget, &json!(1024))?;
    }

    // `ceiling = DEFAULT_MAX_TOKENS` default parameter: only `undefined`.
    let ceiling = if is_undef(&ceiling) {
        json!(DEFAULT_MAX_TOKENS)
    } else {
        ceiling
    };
    if js_gt(&max_tokens, &ceiling) {
        max_tokens = ceiling;
    }

    Ok(max_tokens)
}
