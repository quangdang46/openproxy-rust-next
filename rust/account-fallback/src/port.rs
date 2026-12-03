//! Port of `open-sse/services/accountFallback.js` — account cooldown /
//! fallback-decision / model-lock helpers.
//!
//! All 14 function exports are ported. `MODEL_LOCK_PREFIX` / `MODEL_LOCK_ALL`
//! stay JS-side literals in the adapter.
//!
//! `Date.now()` is injected: the JS adapter appends `Date.now()` as a trailing
//! argument to the 9 time-dependent exports; pure exports take no `now`.
//!
//! Fidelity notes:
//! - `new Date(x)` parses an ISO-8601 subset (YYYY[-MM[-DD]], [Tt ]HH:MM[:SS[.f]]],
//!   Z/z/±HH:MM/±HHMM, expanded ±YYYYYY years, day-overflow like V8). Other
//!   V8-accepted forms (US `MM/DD/YYYY`, month names, whitespace-padded,
//!   single-digit fields, `YYYY/MM/DD`) yield NaN — documented limitation;
//!   producers only ever emit `toISOString()`.
//! - Offset-less date-times resolve via the host TZ (chrono::Local), matching
//!   V8's local-time semantics; date-only forms are UTC.
//! - Lone-surrogate strings cross as `$utf16`; ill-formed output keys/strings
//!   are emitted as `$utf16obj`/`$utf16` markers revived by `index.cjs`.

mod pinned;

use serde_json::{Map, Value};

// ---- shared JS-semantics helpers (same conventions as sibling crates) ---------

fn is_undef(v: &Value) -> bool {
    crate::js::is_undefined(v)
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
            if crate::js::string_units(v).is_some() {
                "string"
            } else if crate::js::as_number(v).is_some() {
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
        "number" => crate::js::as_number(v).is_some_and(|n| n != 0.0 && !n.is_nan()),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .is_some_and(|s| s != "0"),
        "string" => crate::js::string_units(v).is_some_and(|u| !u.is_empty()),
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

/// `obj[key]` where `key` may contain lone surrogates — compares UTF-16 units
/// so an ill-formed model name can't collide with a U+FFFD key.
fn prop_units<'a>(v: &'a Value, key_units: &[u16]) -> Option<&'a Value> {
    let o = v.as_object()?;
    o.iter()
        .find(|(k, _)| {
            let ku: Vec<u16> = k.encode_utf16().collect();
            ku == key_units
        })
        .map(|(_, val)| val)
}

/// `String(v)` / template `${v}` for the JSON-representable subset.
fn js_to_string(v: &Value) -> String {
    js_to_string_units(v)
        .map(|u| String::from_utf16_lossy(&u))
        .unwrap_or_default()
}

/// Same, preserving UTF-16 units (lone surrogates stay distinct).
fn js_to_string_units(v: &Value) -> Option<Vec<u16>> {
    match js_typeof(v) {
        "undefined" => Some("undefined".encode_utf16().collect()),
        "object" => {
            if v.is_null() {
                Some("null".encode_utf16().collect())
            } else if let Some(units) = crate::js::string_units(v) {
                Some(units)
            } else if marker(v, "$date").is_some() {
                // Date#toString is locale/TZ dependent; only ever feeds
                // concat-then-parse paths that yield NaN regardless.
                Some("Invalid Date".encode_utf16().collect())
            } else if marker(v, "$map").is_some() {
                Some("[object Map]".encode_utf16().collect())
            } else if marker(v, "$set").is_some() {
                Some("[object Set]".encode_utf16().collect())
            } else if marker(v, "$bigint").is_some() {
                marker(v, "$bigint")
                    .and_then(|b| b.as_str())
                    .map(|s| s.encode_utf16().collect())
            } else if marker(v, "$bytes").is_some() || marker(v, "$buffer").is_some() {
                let bytes = marker(v, "$bytes")
                    .or_else(|| marker(v, "$buffer"))
                    .and_then(|b| b.as_array())
                    .cloned()
                    .unwrap_or_default();
                Some(
                    bytes
                        .iter()
                        .map(|b| {
                            crate::js::as_number(b)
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
                                out.push_str(&js_to_string(x));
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
            crate::js::number_to_string(crate::js::as_number(v).unwrap_or(f64::NAN))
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
        "string" => Some(crate::js::string_units(v).unwrap_or_default()),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .map(|s| s.encode_utf16().collect()),
        _ => None,
    }
}

fn js_to_number(v: &Value) -> f64 {
    match js_typeof(v) {
        "undefined" => f64::NAN,
        "object" => {
            if v.is_null() {
                0.0
            } else if let Some(n) = crate::js::as_number(v) {
                n
            } else if let Some(units) = crate::js::string_units(v) {
                js_str_to_number(&String::from_utf16_lossy(&units))
            } else if let Some(d) = marker(v, "$date").and_then(|d| d.as_str()) {
                js_date_parse_str(d)
            } else {
                js_str_to_number(&js_to_string(v))
            }
        }
        "number" => crate::js::as_number(v).unwrap_or(f64::NAN),
        "boolean" => {
            if matches!(v, Value::Bool(true)) {
                1.0
            } else {
                0.0
            }
        }
        "string" => js_str_to_number(&String::from_utf16_lossy(
            &crate::js::string_units(v).unwrap_or_default(),
        )),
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
    // recorded-literal: JS ToNumber accepts the caller-spelled literals
    // "Infinity"/"+Infinity"/"-Infinity"; they are input vocabulary, not output.
    if t == "Infinity" || t == "+Infinity" {
        return f64::INFINITY;
    }
    // recorded-literal: see above — "-Infinity" is a ToNumber input spelling.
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

// ---- JS arithmetic ------------------------------------------------------------

/// `Math.max`/`Math.min` on already-numeric args: NaN propagates, ±0 honored.
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() && b.is_sign_negative() {
            -0.0
        } else {
            0.0
        };
    }
    a.max(b)
}

fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() || b.is_sign_negative() {
            -0.0
        } else {
            0.0
        };
    }
    a.min(b)
}

/// `a - b` where `b` is the numeric literal used by this module. BigInt throws.
fn js_sub_num(v: &Value, n: f64) -> Result<f64, String> {
    if js_typeof(v) == "bigint" {
        return Err(
            "TypeError: Cannot mix BigInt and other types, use explicit conversions".into(),
        );
    }
    Ok(js_to_number(v) - n)
}

/// `a + b` for `Date.now() + cooldownMs` and `backoffLevel + 1`.
/// Returns the JS result as a Value (number or string); BigInt mix throws.
fn js_add(a: &Value, b: &Value) -> Result<Value, String> {
    let a_bigint = js_typeof(a) == "bigint";
    let b_bigint = js_typeof(b) == "bigint";
    if a_bigint || b_bigint {
        // BigInt + BigInt can't occur here (one side is always a number);
        // BigInt + anything else → TypeError.
        return Err(
            "TypeError: Cannot mix BigInt and other types, use explicit conversions".into(),
        );
    }
    if add_side_is_string(a) || add_side_is_string(b) {
        let sa = if add_side_is_string(a) {
            js_to_string(a)
        } else {
            number_prim_string(a)
        };
        let sb = if add_side_is_string(b) {
            js_to_string(b)
        } else {
            number_prim_string(b)
        };
        // Lone-surrogate concat results can't be valid dates anyway; the
        // lossy string feeds only `js_date_parse_str` → NaN.
        return Ok(Value::String(format!("{sa}{sb}")));
    }
    Ok(crate::js::number(js_to_number(a) + js_to_number(b)))
}

/// Does this operand's ToPrimitive yield a String (→ `+` concatenates)?
/// Wire objects have no `valueOf`/`toString` overrides, so every non-`$num`
/// object ToPrimitives to a string; `$num` is the only numeric object.
fn add_side_is_string(v: &Value) -> bool {
    match js_typeof(v) {
        "string" => true,
        "object" => !v.is_null() && crate::js::as_number(v).is_none(),
        _ => false,
    }
}

/// Render a numeric-side primitive for `+` string concat.
fn number_prim_string(v: &Value) -> String {
    match js_typeof(v) {
        "number" => crate::js::number_to_string(crate::js::as_number(v).unwrap_or(f64::NAN)),
        "boolean" => {
            if matches!(v, Value::Bool(true)) {
                "1".into()
            } else {
                "0".into()
            }
        }
        "undefined" => "NaN".into(),
        "object" => {
            if v.is_null() {
                "0".into()
            } else {
                crate::js::number_to_string(js_to_number(v))
            }
        }
        _ => js_to_string(v),
    }
}

// ---- strict equality ------------------------------------------------------------

fn strict_eq(a: &Value, b: &Value) -> bool {
    let (ta, tb) = (js_typeof(a), js_typeof(b));
    if ta != tb {
        return false;
    }
    match ta {
        "number" => {
            let (x, y) = (
                crate::js::as_number(a).unwrap_or(f64::NAN),
                crate::js::as_number(b).unwrap_or(f64::NAN),
            );
            x == y // NaN !== NaN; -0 === +0
        }
        "string" => {
            crate::js::string_units(a).unwrap_or_default()
                == crate::js::string_units(b).unwrap_or_default()
        }
        "boolean" => matches!(a, Value::Bool(true)) == matches!(b, Value::Bool(true)),
        "bigint" => {
            marker(a, "$bigint").and_then(|x| x.as_str())
                == marker(b, "$bigint").and_then(|x| x.as_str())
        }
        "undefined" => true,
        "object" => a.is_null() && b.is_null(), // distinct objects never ===
        _ => false,
    }
}

fn strict_eq_num(a: &Value, n: f64) -> bool {
    js_typeof(a) == "number" && crate::js::as_number(a) == Some(n)
}

/// `now` arg: explicit epoch-ms value, or — when omitted (`$undefined`, as the
/// diff harness pads missing args) — the clock, matching `Date.now()`. Under
/// `record`/`diff`/`gate` the pinned clock (`pinned.json`) is used; in
/// production `pinned::now_ms()` falls back to the real system clock.
fn resolve_now(now: &Value) -> f64 {
    if is_undef(now) {
        pinned::now_ms()
    } else {
        js_to_number(now)
    }
}

// ---- Date -----------------------------------------------------------------------

const MAX_TIME_MS: f64 = 8.64e15;

/// `new Date(v).getTime()` → epoch ms, NaN when invalid. BigInt throws.
fn js_date_get_time(v: &Value) -> Result<f64, String> {
    match js_typeof(v) {
        "bigint" => Err("TypeError: Cannot convert a BigInt value to a number".into()),
        "number" => Ok(time_clip(crate::js::as_number(v).unwrap_or(f64::NAN))),
        "string" => Ok(js_date_parse_units(
            &crate::js::string_units(v).unwrap_or_default(),
        )),
        "boolean" => Ok(if matches!(v, Value::Bool(true)) {
            1.0
        } else {
            0.0
        }),
        "undefined" => Ok(f64::NAN),
        "object" => {
            if v.is_null() {
                return Ok(0.0);
            }
            if let Some(n) = crate::js::as_number(v) {
                return Ok(time_clip(n));
            }
            if let Some(units) = crate::js::string_units(v) {
                return Ok(js_date_parse_units(&units));
            }
            if let Some(d) = marker(v, "$date").and_then(|d| d.as_str()) {
                return Ok(if d == "Invalid" {
                    f64::NAN
                } else {
                    js_date_parse_str(d)
                });
            }
            if marker(v, "$bigint").is_some() {
                return Err("TypeError: Cannot convert a BigInt value to a number".into());
            }
            // Other objects → ToPrimitive → string → parse (≈ always NaN).
            Ok(js_date_parse_str(&js_to_string(v)))
        }
        _ => Ok(f64::NAN),
    }
}

/// `Date` time clip: NaN/±Infinity/out-of-range → NaN, else truncate toward 0.
fn time_clip(ms: f64) -> f64 {
    if !ms.is_finite() || ms.abs() > MAX_TIME_MS {
        return f64::NAN;
    }
    let t = ms.trunc();
    if t == 0.0 { 0.0 } else { t }
}

/// `new Date().toISOString()` / `date.toISOString()` for an epoch-ms value.
fn epoch_to_iso(ms: f64) -> Result<String, String> {
    if !ms.is_finite() || ms.abs() > MAX_TIME_MS {
        return Err("RangeError: Invalid time value".into());
    }
    let ms_i = ms.trunc() as i64;
    let days = ms_i.div_euclid(86_400_000);
    let rem = ms_i.rem_euclid(86_400_000);
    let (y, m, d) = civil_from_days(days);
    let hh = rem / 3_600_000;
    let mm = rem % 3_600_000 / 60_000;
    let ss = rem % 60_000 / 1_000;
    let fff = rem % 1_000;
    let ystr = if (0..=9999).contains(&y) {
        format!("{y:04}")
    } else if y < 0 {
        format!("-{:06}", -y)
    } else {
        format!("+{y:06}")
    };
    Ok(format!(
        "{ystr}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}.{fff:03}Z"
    ))
}

/// Howard Hinnant's civil-from-days.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// V8 `Date.parse` ISO-8601 subset → epoch ms (NaN when unparseable).
/// Accepts: `YYYY`, `YYYY-MM`, `YYYY-MM-DD`, expanded `±YYYYYY` years,
/// `[Tt ]HH:MM[:SS[.frac]]`, zone `Z|z|±HH:MM|±HHMM`; date-only → UTC,
/// offset-less date-time → host-local, day overflow allowed (Feb 30 → Mar 1).
fn js_date_parse_str(s: &str) -> f64 {
    let u: Vec<u16> = s.encode_utf16().collect();
    js_date_parse_units(&u)
}

fn js_date_parse_units(units: &[u16]) -> f64 {
    // Work on ASCII; any non-ASCII → NaN (all accepted forms are ASCII).
    if units.iter().any(|u| *u > 0x7F) {
        return f64::NAN;
    }
    let s = String::from_utf16_lossy(units);
    let s = s.trim_matches(|c: char| {
        matches!(
            c,
            '\u{0009}'..='\u{000d}' | ' ' | '\u{00a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}'
                | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
        )
    });
    if s.is_empty() {
        return f64::NAN;
    }
    let r = js_date_parse_iso(s);
    if r.is_nan() {
        js_date_parse_legacy(s)
    } else {
        r
    }
}

/// V8 ISO-8601 subset (strict forms only; legacy fallback lives separately).
fn js_date_parse_iso(s: &str) -> f64 {
    let b = s.as_bytes();
    let n = b.len();
    let mut i = 0usize;

    // Year: 4 digits, or sign + 6 digits.
    let year: i64;
    if i < n && (b[i] == b'+' || b[i] == b'-') {
        if i + 7 > n {
            return f64::NAN;
        }
        let sign = if b[i] == b'-' { -1i64 } else { 1i64 };
        let mut y = 0i64;
        for j in 1..7 {
            if !b[i + j].is_ascii_digit() {
                return f64::NAN;
            }
            y = y * 10 + (b[i + j] - b'0') as i64;
        }
        year = sign * y;
        i += 7;
    } else {
        if i + 4 > n {
            return f64::NAN;
        }
        let mut y = 0i64;
        for j in 0..4 {
            if !b[i + j].is_ascii_digit() {
                return f64::NAN;
            }
            y = y * 10 + (b[i + j] - b'0') as i64;
        }
        year = y;
        i += 4;
    }

    let mut month: i64 = 1;
    let mut day: i64 = 1;

    // Optional -MM and -DD.
    if i < n && b[i] == b'-' {
        if i + 3 > n || !b[i + 1].is_ascii_digit() || !b[i + 2].is_ascii_digit() {
            return f64::NAN;
        }
        month = (b[i + 1] - b'0') as i64 * 10 + (b[i + 2] - b'0') as i64;
        i += 3;
        if !(1..=12).contains(&month) {
            return f64::NAN;
        }
        if i < n && b[i] == b'-' {
            if i + 3 > n || !b[i + 1].is_ascii_digit() || !b[i + 2].is_ascii_digit() {
                return f64::NAN;
            }
            day = (b[i + 1] - b'0') as i64 * 10 + (b[i + 2] - b'0') as i64;
            i += 3;
            if !(1..=31).contains(&day) {
                return f64::NAN;
            }
        }
    }

    // Optional time part: [Tt ]HH:MM[:SS[.frac]] — hour alone invalid.
    let mut hour = 0i64;
    let mut minute = 0i64;
    let mut second = 0i64;
    let mut frac_ms = 0.0f64;
    let mut has_time = false;
    let mut zone_min: Option<i64> = None; // None → date-only UTC or local
    let mut local_time = false;

    if i < n && (b[i] == b'T' || b[i] == b't' || b[i] == b' ') {
        i += 1;
        has_time = true;
        local_time = true;
        // HH:MM required.
        if i + 5 > n
            || !b[i].is_ascii_digit()
            || !b[i + 1].is_ascii_digit()
            || b[i + 2] != b':'
            || !b[i + 3].is_ascii_digit()
            || !b[i + 4].is_ascii_digit()
        {
            return f64::NAN;
        }
        hour = (b[i] - b'0') as i64 * 10 + (b[i + 1] - b'0') as i64;
        minute = (b[i + 3] - b'0') as i64 * 10 + (b[i + 4] - b'0') as i64;
        i += 5;
        if hour > 24 || minute > 59 {
            return f64::NAN;
        }
        if i < n && b[i] == b':' {
            i += 1;
            if i + 2 > n || !b[i].is_ascii_digit() || !b[i + 1].is_ascii_digit() {
                return f64::NAN;
            }
            second = (b[i] - b'0') as i64 * 10 + (b[i + 1] - b'0') as i64;
            i += 2;
            if second > 59 {
                return f64::NAN;
            }
            if i < n && b[i] == b'.' {
                i += 1;
                let start = i;
                while i < n && b[i].is_ascii_digit() {
                    i += 1;
                }
                if i == start {
                    return f64::NAN;
                }
                let digits = i - start;
                let frac_str: String = s[start..i].chars().collect();
                let frac = frac_str.parse::<f64>().unwrap_or(0.0);
                frac_ms = (frac / 10f64.powi(digits as i32) * 1000.0).trunc();
            }
        }
        if hour == 24 && (minute != 0 || second != 0 || frac_ms != 0.0) {
            return f64::NAN;
        }
        // Zone.
        if i < n {
            match b[i] {
                b'Z' | b'z' => {
                    i += 1;
                    zone_min = Some(0);
                    local_time = false;
                }
                b'+' | b'-' => {
                    let sign = if b[i] == b'-' { -1i64 } else { 1i64 };
                    i += 1;
                    // ±HH then mandatory :MM or MM.
                    if i + 2 > n || !b[i].is_ascii_digit() || !b[i + 1].is_ascii_digit() {
                        return f64::NAN;
                    }
                    let zh = (b[i] - b'0') as i64 * 10 + (b[i + 1] - b'0') as i64;
                    i += 2;
                    let zm;
                    if i < n && b[i] == b':' {
                        i += 1;
                        if i + 2 > n || !b[i].is_ascii_digit() || !b[i + 1].is_ascii_digit() {
                            return f64::NAN;
                        }
                        zm = (b[i] - b'0') as i64 * 10 + (b[i + 1] - b'0') as i64;
                        i += 2;
                    } else if i + 2 <= n && b[i].is_ascii_digit() && b[i + 1].is_ascii_digit() {
                        zm = (b[i] - b'0') as i64 * 10 + (b[i + 1] - b'0') as i64;
                        i += 2;
                    } else {
                        return f64::NAN;
                    }
                    if zh > 23 || zm > 59 {
                        return f64::NAN;
                    }
                    zone_min = Some(sign * (zh * 60 + zm));
                    local_time = false;
                }
                _ => return f64::NAN,
            }
        }
    }

    if i != n {
        return f64::NAN;
    }

    // "YYYY" alone → Jan 1 UTC (V8). "YYYY-MM" → day 1 UTC.
    let days = days_from_civil(year, month, day);
    let mut secs = days * 86_400 + hour * 3600 + minute * 60 + second;
    if let Some(zm) = zone_min {
        secs -= zm * 60;
    } else if has_time && local_time {
        // Local time → UTC: iterate offset once (DST edge approximation).
        let t0 = secs as f64 * 1000.0;
        let off1 = local_offset_seconds(t0);
        let t1 = t0 - off1 as f64 * 1000.0;
        let off2 = local_offset_seconds(t1);
        secs -= off2 as i64;
    }
    let ms = secs as f64 * 1000.0 + frac_ms;
    time_clip(ms)
}

/// UTC offset in seconds for the host TZ at `utc_ms` (two-pass handled by caller).
fn local_offset_seconds(utc_ms: f64) -> i32 {
    let Some(dt) = chrono::DateTime::from_timestamp_millis(utc_ms.trunc() as i64) else {
        return 0;
    };
    dt.with_timezone(&chrono::Local).offset().local_minus_utc()
}

// ---- V8 legacy Date.parse fallback ----------------------------------------------
//
// Covers the probed V8 grammar: optional leading junk/weekday words, month-name
// dates in any order, US-style numeric dates (month-first unless the first
// number exceeds 31), flexible separators (space , . - / and none), optional
// HH:MM[:SS[.frac]] with space-separated AM/PM, and zone words
// (UTC/GMT/Z + US abbreviations). Missing year defaults to 2001; a 1-2 digit
// year uses the ≤49→2000s / ≥50→1900s pivot. Everything is host-local unless a
// zone is given. Exotic forms V8 accepts but this doesn't are documented as
// UNKNOWN in the unit spec.

const MONTH_NAMES: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// alpha word → month index (1-12) when it is a ≥3-letter prefix of the full
/// month name (case-insensitive; "sept" works via the september prefix).
fn month_from_word(w: &str) -> Option<i64> {
    let lw = w.to_ascii_lowercase();
    if lw.len() < 3 {
        return None;
    }
    MONTH_NAMES
        .iter()
        .position(|m| m.starts_with(&lw))
        .map(|i| i as i64 + 1)
}

/// Zone word → offset minutes east of UTC.
fn zone_offset_minutes(w: &str) -> Option<i64> {
    Some(match w.to_ascii_lowercase().as_str() {
        "utc" | "gmt" | "z" | "ut" => 0,
        "est" => -300,
        "edt" => -240,
        "cst" => -360,
        "cdt" => -300,
        "mst" => -420,
        "mdt" => -360,
        "pst" => -480,
        "pdt" => -420,
        _ => return None,
    })
}

struct Lp<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Lp<'a> {
    fn skip_seps(&mut self) {
        // Field separators: whitespace, comma, dot, dash, slash.
        while self.i < self.b.len()
            && matches!(
                self.b[self.i],
                b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c | b',' | b'.' | b'-' | b'/'
            )
        {
            self.i += 1;
        }
    }
    fn skip_ws(&mut self) {
        while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }
    /// 1+ ASCII digits → value (saturating at i64::MAX for absurd lengths).
    fn uint(&mut self) -> Option<(i64, usize)> {
        let s = self.i;
        let mut v: i64 = 0;
        while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
            v = v
                .saturating_mul(10)
                .saturating_add((self.b[self.i] - b'0') as i64);
            self.i += 1;
        }
        if self.i == s {
            None
        } else {
            Some((v, self.i - s))
        }
    }
    fn word_str(&self, s: usize, len: usize) -> String {
        String::from_utf8_lossy(&self.b[s..s + len]).into_owned()
    }
}

/// 2-digit-or-fewer year pivot: ≤49 → 2000s, ≥50 → 1900s; ≥3 digits literal.
fn legacy_year(v: i64, digits: usize) -> i64 {
    if digits <= 2 {
        if v <= 49 { v + 2000 } else { v + 1900 }
    } else {
        v
    }
}

/// Parse `HH:MM[:SS[.frac]]` + optional space-separated AM/PM. Returns
/// (hour, minute, second, frac_ms).
fn legacy_time(p: &mut Lp) -> Option<(i64, i64, i64, f64)> {
    let save = p.i;
    let (h, hd) = p.uint()?;
    if hd > 2 || p.i >= p.b.len() || p.b[p.i] != b':' {
        p.i = save;
        return None;
    }
    p.i += 1;
    let (m, md) = p.uint()?;
    if md != 2 || m > 59 {
        p.i = save;
        return None;
    }
    let mut sec = 0i64;
    let mut frac = 0.0f64;
    if p.i < p.b.len() && p.b[p.i] == b':' {
        p.i += 1;
        let (s2, sd) = p.uint()?;
        if sd != 2 || s2 > 59 {
            p.i = save;
            return None;
        }
        sec = s2;
        if p.i < p.b.len() && p.b[p.i] == b'.' {
            p.i += 1;
            let fs = p.i;
            let mut val = 0.0f64;
            let mut digits = 0usize;
            while p.i < p.b.len() && p.b[p.i].is_ascii_digit() {
                if digits < 18 {
                    val = val * 10.0 + (p.b[p.i] - b'0') as f64;
                }
                digits += 1;
                p.i += 1;
            }
            if digits == 0 {
                p.i = save;
                return None;
            }
            frac = (val / 10f64.powi(digits.min(18) as i32) * 1000.0).trunc();
            let _ = fs;
        }
    }
    // AM/PM requires preceding whitespace.
    let mut ampm: Option<bool> = None; // true = PM
    let mut j = p.i;
    if j < p.b.len() && p.b[j].is_ascii_whitespace() {
        while j < p.b.len() && p.b[j].is_ascii_whitespace() {
            j += 1;
        }
        let ws = j;
        while j < p.b.len() && p.b[j].is_ascii_alphabetic() {
            j += 1;
        }
        if j > ws {
            let w = String::from_utf8_lossy(&p.b[ws..j]).to_ascii_lowercase();
            ampm = match w.as_str() {
                "am" | "a.m." => Some(false),
                "pm" | "p.m." => Some(true),
                _ => None,
            };
            // "a.m." contains dots — alpha_word scan stops at '.', so also try
            // the dotted form by re-scanning generously below.
            if ampm.is_none() {
                // Try consuming [ap].m. style: rewind and match manually.
                j = ws;
                let mut k = j;
                while k < p.b.len() && (p.b[k].is_ascii_alphabetic() || p.b[k] == b'.') {
                    k += 1;
                }
                let w2 = String::from_utf8_lossy(&p.b[ws..k]).to_ascii_lowercase();
                ampm = match w2.as_str() {
                    "am" | "a.m." => Some(false),
                    "pm" | "p.m." => Some(true),
                    _ => None,
                };
                j = k;
            }
            if ampm.is_some() {
                p.i = j;
            }
        }
    }
    let (mut hour, minute, second) = (h, m, sec);
    match ampm {
        Some(is_pm) => {
            if !(0..=12).contains(&hour) {
                p.i = save;
                return None;
            }
            hour = hour % 12 + if is_pm { 12 } else { 0 };
        }
        None => {
            if hour > 24 || (hour == 24 && (minute != 0 || second != 0 || frac != 0.0)) {
                p.i = save;
                return None;
            }
        }
    }
    Some((hour, minute, second, frac))
}

/// Full legacy parse → epoch ms (NaN when it doesn't match).
fn js_date_parse_legacy(s: &str) -> f64 {
    let b = s.as_bytes();
    let mut p = Lp { b, i: 0 };

    // Skip leading words that aren't month names (weekday names, junk like
    // "XYZ" — V8 tolerates them) plus separators.
    loop {
        let save = p.i;
        if let Some((ws, wl)) = {
            let mut q = p.i;
            if q < b.len() && b[q].is_ascii_alphabetic() {
                while q < b.len() && b[q].is_ascii_alphabetic() {
                    q += 1;
                }
                Some((p.i, q - p.i))
            } else {
                None
            }
        } {
            let _ = wl;
            let word = p.word_str(ws, wl);
            if month_from_word(&word).is_some() {
                break; // date starts here — don't consume
            }
            p.i = ws + wl;
            p.skip_seps();
            if p.i == save {
                break;
            }
            continue;
        }
        p.i = save;
        break;
    }
    p.skip_ws();

    let mut year: i64 = 2001; // V8 default when the year is omitted
    let mut month: i64 = 0;
    let mut day: i64 = 1;
    let mut have_date = false;

    // Peek: alpha month word or digits?
    let save0 = p.i;
    if let Some((ws, wl)) = {
        if p.i < b.len() && b[p.i].is_ascii_alphabetic() {
            let mut q = p.i;
            while q < b.len() && b[q].is_ascii_alphabetic() {
                q += 1;
            }
            Some((p.i, q - p.i))
        } else {
            None
        }
    } {
        let word = p.word_str(ws, wl);
        if let Some(m) = month_from_word(&word) {
            month = m;
            p.i = ws + wl;
            p.skip_seps();
            have_date = true;
            // Numbers after the month: 1 → day(≤31, year=2001) or year(>31, day=1);
            // 2 → day + year.
            if let Some((a, ad)) = p.uint() {
                p.skip_seps();
                if a > 31 {
                    year = legacy_year(a, ad);
                    day = 1;
                } else {
                    day = a;
                    // Optional second number = year (a ':' after the digits
                    // means it was a time like "3:04", not a year).
                    p.skip_seps();
                    let save_n = p.i;
                    if p.i < b.len()
                        && b[p.i].is_ascii_digit()
                        && let Some((y, yd)) = p.uint()
                    {
                        if p.i < b.len() && b[p.i] == b':' {
                            p.i = save_n;
                        } else {
                            year = legacy_year(y, yd);
                        }
                    }
                }
            } else {
                // "Jan" alone → NaN (no date fields).
                return f64::NAN;
            }
        }
    }
    if !have_date {
        p.i = save0;
        // Numeric or day-first/year-first forms.
        if let Some((n1, d1)) = p.uint() {
            p.skip_seps();
            // Month-name after the number → day-first (≤31) or year-first (>31).
            if p.i < b.len() && b[p.i].is_ascii_alphabetic() {
                let mut q = p.i;
                while q < b.len() && b[q].is_ascii_alphabetic() {
                    q += 1;
                }
                let word = p.word_str(p.i, q - p.i);
                if let Some(m) = month_from_word(&word) {
                    month = m;
                    p.i = q;
                    p.skip_seps();
                    have_date = true;
                    if n1 > 31 {
                        // Year-first: Y Mon D
                        year = legacy_year(n1, d1);
                        if let Some((dv, dd)) = p.uint() {
                            day = dv;
                            let _ = dd;
                        } else {
                            return f64::NAN;
                        }
                    } else {
                        // Day-first: D Mon Y(optional → 2001)
                        day = n1;
                        let save_y = p.i;
                        if p.i < b.len()
                            && b[p.i].is_ascii_digit()
                            && let Some((y, yd)) = p.uint()
                        {
                            if p.i < b.len() && b[p.i] == b':' {
                                p.i = save_y;
                            } else {
                                year = legacy_year(y, yd);
                            }
                        }
                    }
                }
            }
            if !have_date {
                // Pure numeric date: need 2 more numbers with / . - separators.
                // First number >31 → Y/M/D, else M/D/Y.
                p.i = save0;
                let mut nums: Vec<(i64, usize)> = vec![];
                let mut ok = true;
                for k in 0..3 {
                    if k > 0 {
                        // Require a non-space separator char.
                        if p.i >= b.len() || !matches!(b[p.i], b'/' | b'.' | b'-') {
                            ok = false;
                            break;
                        }
                        p.i += 1;
                        // separators may repeat? V8 is strict: single sep.
                    }
                    p.skip_ws();
                    match p.uint() {
                        Some(t) => nums.push(t),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok || nums.len() != 3 {
                    return f64::NAN;
                }
                have_date = true;
                let y_m_d = nums[0].0 > 31;
                let (yy, mm, dd) = if y_m_d {
                    (nums[0], nums[1], nums[2])
                } else {
                    (nums[2], nums[0], nums[1])
                };
                year = legacy_year(yy.0, yy.1);
                month = mm.0;
                day = dd.0;
            }
        }
    }
    if !have_date || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return f64::NAN;
    }

    // Optional time.
    let mut hour = 0i64;
    let mut minute = 0i64;
    let mut second = 0i64;
    let mut frac = 0.0f64;
    {
        let save_t = p.i;
        p.skip_ws();
        if p.i < b.len() && b[p.i].is_ascii_digit() {
            if let Some((h, mi, s, f)) = legacy_time(&mut p) {
                hour = h;
                minute = mi;
                second = s;
                frac = f;
            } else {
                p.i = save_t;
            }
        } else {
            p.i = save_t;
        }
    }

    // Optional zone word.
    let mut zone_min: Option<i64> = None;
    p.skip_ws();
    if p.i < b.len() && b[p.i].is_ascii_alphabetic() {
        let mut q = p.i;
        while q < b.len() && b[q].is_ascii_alphabetic() {
            q += 1;
        }
        let word = p.word_str(p.i, q - p.i);
        if let Some(z) = zone_offset_minutes(&word) {
            zone_min = Some(z);
            p.i = q;
        }
    }
    p.skip_ws();
    if p.i != b.len() {
        return f64::NAN;
    }

    let days = days_from_civil(year, month, day);
    let mut secs = days * 86_400 + hour * 3600 + minute * 60 + second;
    if let Some(zm) = zone_min {
        secs -= zm * 60;
    } else {
        // Legacy dates are host-local wall time (even date-only).
        let t0 = secs as f64 * 1000.0;
        let off1 = local_offset_seconds(t0);
        let t1 = t0 - off1 as f64 * 1000.0;
        let off2 = local_offset_seconds(t1);
        secs -= off2 as i64;
    }
    time_clip(secs as f64 * 1000.0 + frac)
}

// ---- JSON.stringify --------------------------------------------------------------

/// JS `JSON.stringify` for a wire value (port of the sse crate's engine).
fn write_json(v: &Value, out: &mut String) -> Result<(), String> {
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
                    write_json(item, out)?;
                }
            }
            out.push(']');
        }
        Value::Object(o) => {
            if o.len() == 1 {
                if marker(v, "$bigint").is_some() {
                    return Err("TypeError: Do not know how to serialize a BigInt".into());
                }
                if let Some(d) = marker(v, "$date").and_then(|d| d.as_str()) {
                    if d == "Invalid" {
                        out.push_str("null");
                    } else {
                        out.push_str(&serde_json::to_string(d).unwrap_or_default());
                    }
                    return Ok(());
                }
                if marker(v, "$map").is_some() || marker(v, "$set").is_some() {
                    out.push_str("{}");
                    return Ok(());
                }
                if let Some(arr) = marker(v, "$buffer").and_then(|b| b.as_array()) {
                    out.push_str("{\"type\":\"Buffer\",\"data\":[");
                    for (i, b) in arr.iter().enumerate() {
                        if i > 0 {
                            out.push(',');
                        }
                        write_json(b, out)?;
                    }
                    out.push_str("]}");
                    return Ok(());
                }
                if let Some(n) = crate::js::as_number(v) {
                    if n.is_finite() {
                        out.push_str(&crate::js::number_to_string(n));
                    } else {
                        out.push_str("null");
                    }
                    return Ok(());
                }
                if let Some(s) = crate::js::string_units(v) {
                    out.push_str(
                        &serde_json::to_string(&String::from_utf16_lossy(&s)).unwrap_or_default(),
                    );
                    return Ok(());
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
                write_json(val, out)?;
            }
            out.push('}');
        }
    }
    Ok(())
}

/// `JSON.stringify(v)` → Option (None = JS `undefined` result).
fn js_json_stringify(v: &Value) -> Result<Option<String>, String> {
    if is_undef(v) {
        return Ok(None);
    }
    // Uint8Array serializes as {"0":..} object, not the $bytes shortcut —
    // emulate: $bytes → object of index keys.
    if marker(v, "$bytes").is_some() {
        let arr = marker(v, "$bytes")
            .and_then(|b| b.as_array())
            .cloned()
            .unwrap_or_default();
        let mut out = String::from("{");
        for (i, b) in arr.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&format!("\"{i}\":"));
            write_json(b, &mut out)?;
        }
        out.push('}');
        return Ok(Some(out));
    }
    let mut out = String::new();
    write_json(v, &mut out)?;
    Ok(Some(out))
}

// ---- lowercase -------------------------------------------------------------------

/// `String.prototype.toLowerCase` — sufficient for `includes(ASCII rule)`:
/// lone surrogates become U+FFFD (still non-ASCII, can't affect ASCII matches).
fn js_lower_units(units: &[u16]) -> Vec<u16> {
    let s = String::from_utf16_lossy(units).to_lowercase();
    s.encode_utf16().collect()
}

fn units_contains(haystack: &[u16], needle: &[u16]) -> bool {
    if needle.is_empty() {
        return true;
    }
    haystack.windows(needle.len()).any(|w| w == needle)
}

// ---- object key order / spread -----------------------------------------------------

/// Canonical array-index key → Some(index), else None (JS own-key ordering).
fn canonical_index_str(key: &str) -> Option<usize> {
    if key.is_empty() || key.len() > 10 || !key.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if key.len() > 1 && key.starts_with('0') {
        return None;
    }
    let n: usize = key.parse().ok()?;
    (n < 4_294_967_295).then_some(n)
}

/// Own enumerable string-keyed props of `v` in JS own-key order
/// (integer indices ascending, then insertion order).
fn own_pairs(v: &Value) -> Vec<(String, Value)> {
    let pairs: Vec<(String, Value)> = match v {
        Value::Object(o) => {
            if is_markerish(v) {
                vec![]
            } else {
                o.iter().map(|(k, val)| (k.clone(), val.clone())).collect()
            }
        }
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, val)| (i.to_string(), val.clone()))
            .collect(),
        _ => vec![],
    };
    // JS order: canonical integer keys first (numeric), rest insertion order.
    let (mut idx, rest): (Vec<_>, Vec<_>) = pairs
        .into_iter()
        .partition(|(k, _)| canonical_index_str(k).is_some());
    idx.sort_by_key(|(k, _)| canonical_index_str(k));
    idx.extend(rest);
    idx
}

fn is_markerish(v: &Value) -> bool {
    [
        "$undefined",
        "$utf16",
        "$num",
        "$bigint",
        "$date",
        "$bytes",
        "$buffer",
        "$map",
        "$set",
        "$utf16obj",
        "$aliasproto",
    ]
    .iter()
    .any(|k| marker(v, k).is_some())
}

/// `{...v}` own-enumerable pairs. Strings → per-code-unit index entries.
fn spread_pairs(v: &Value) -> Vec<(String, Value)> {
    match js_typeof(v) {
        "string" => {
            let units = crate::js::string_units(v).unwrap_or_default();
            units
                .iter()
                .enumerate()
                .map(|(i, u)| {
                    let val = if (0xD800..=0xDFFF).contains(u) {
                        serde_json::json!({ "$utf16": [*u] })
                    } else {
                        Value::String(String::from_utf16_lossy(&[*u]))
                    };
                    (i.to_string(), val)
                })
                .collect()
        }
        "object" => {
            if v.is_null() || is_undef(v) {
                return vec![];
            }
            // Typed arrays spread as index→byte.
            if let Some(bytes) = marker(v, "$bytes").or_else(|| marker(v, "$buffer"))
                && let Some(arr) = bytes.as_array()
            {
                return arr
                    .iter()
                    .enumerate()
                    .map(|(i, b)| {
                        (
                            i.to_string(),
                            crate::js::number(crate::js::as_number(b).unwrap_or(0.0)),
                        )
                    })
                    .collect();
            }
            own_pairs(v)
        }
        _ => vec![],
    }
}

/// Build `{...account, k1:v1, ...}` — overrides update in place, new keys append.
fn spread_with_overrides(v: &Value, overrides: &[(&str, Value)]) -> Value {
    let mut pairs = spread_pairs(v);
    for (key, val) in overrides {
        if let Some(existing) = pairs.iter_mut().find(|(k, _)| k == key) {
            existing.1 = val.clone();
        } else {
            pairs.push((key.to_string(), val.clone()));
        }
    }
    let mut map = Map::new();
    for (k, val) in pairs {
        map.insert(k, val);
    }
    Value::Object(map)
}

// ---- member access that throws like JS -------------------------------------------

/// `obj[key]` — throws the V8 TypeError on null/undefined receivers.
fn member_read<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    match js_typeof(v) {
        "object" if v.is_null() => Err(format!(
            "TypeError: Cannot read properties of null (reading '{key}')"
        )),
        "undefined" => Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{key}')"
        )),
        "object" => Ok(safe_prop(v, key)),
        _ => Ok(None),
    }
}

// ---- ERROR_RULES snapshot ---------------------------------------------------------
// From open-sse/config/errorConfig.js (values inlined; file is static config).

struct Rule {
    provider: Option<&'static str>,
    text: Option<&'static str>,
    status: Option<i64>,
    cooldown_ms: f64,
    backoff: bool,
    model_scoped: bool,
}

const LONG: f64 = 120_000.0;
const SHORT: f64 = 5_000.0;
const MAX_RL: f64 = 1_800_000.0;
const TRANSIENT: f64 = 30_000.0;

const ERROR_RULES: &[Rule] = &[
    Rule {
        provider: Some("codex"),
        text: Some("model is not supported when using codex with a chatgpt account"),
        status: None,
        cooldown_ms: MAX_RL,
        backoff: false,
        model_scoped: false,
    },
    Rule {
        provider: Some("codebuddy-intl"),
        text: Some("request illegal"),
        status: None,
        cooldown_ms: 0.0,
        backoff: true,
        model_scoped: false,
    },
    Rule {
        provider: Some("codebuddy-intl"),
        text: Some("conversation id missing"),
        status: None,
        cooldown_ms: 0.0,
        backoff: true,
        model_scoped: false,
    },
    Rule {
        provider: Some("nvidia"),
        text: Some("degraded"),
        status: None,
        cooldown_ms: 900_000.0,
        backoff: false,
        model_scoped: true,
    },
    Rule {
        provider: None,
        text: Some("no credentials"),
        status: None,
        cooldown_ms: LONG,
        backoff: false,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: Some("request not allowed"),
        status: None,
        cooldown_ms: SHORT,
        backoff: false,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: Some("improperly formed request"),
        status: None,
        cooldown_ms: LONG,
        backoff: false,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: Some("rate limit"),
        status: None,
        cooldown_ms: 0.0,
        backoff: true,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: Some("too many requests"),
        status: None,
        cooldown_ms: 0.0,
        backoff: true,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: Some("quota exceeded"),
        status: None,
        cooldown_ms: 0.0,
        backoff: true,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: Some("insufficient credit"),
        status: None,
        cooldown_ms: 0.0,
        backoff: true,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: Some("credit balance is too low"),
        status: None,
        cooldown_ms: 0.0,
        backoff: true,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: Some("capacity"),
        status: None,
        cooldown_ms: 0.0,
        backoff: true,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: Some("overloaded"),
        status: None,
        cooldown_ms: 0.0,
        backoff: true,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: None,
        status: Some(401),
        cooldown_ms: LONG,
        backoff: false,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: None,
        status: Some(402),
        cooldown_ms: LONG,
        backoff: false,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: None,
        status: Some(403),
        cooldown_ms: LONG,
        backoff: false,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: None,
        status: Some(404),
        cooldown_ms: LONG,
        backoff: false,
        model_scoped: false,
    },
    Rule {
        provider: None,
        text: None,
        status: Some(429),
        cooldown_ms: 0.0,
        backoff: true,
        model_scoped: false,
    },
];

const BACKOFF_BASE: f64 = 2_000.0;
const BACKOFF_MAX: f64 = 300_000.0;
const BACKOFF_MAX_LEVEL: f64 = 15.0;

/// `getQuotaCooldown(x)` math on an already-numeric level (used internally
/// for the `newBackoffLevel` branch — the JS calls the real export, which is
/// `Math.max(0, level - 1)` then `min(base * 2^lvl, max)`).
fn quota_cooldown_from_level(level: f64) -> f64 {
    let lvl = js_max(0.0, level - 1.0);
    js_min(BACKOFF_BASE * 2f64.powf(lvl), BACKOFF_MAX)
}

/// `getQuotaCooldown(backoffLevel = 0)`.
pub fn get_quota_cooldown(backoff_level: Value) -> Result<Value, String> {
    // `backoffLevel - 1` — subtraction (ToNumeric; BigInt throws).
    let diff = if is_undef(&backoff_level) {
        -1.0 // default 0 - 1
    } else {
        js_sub_num(&backoff_level, 1.0)?
    };
    let level = js_max(0.0, diff);
    let cooldown = js_min(BACKOFF_BASE * 2f64.powf(level), BACKOFF_MAX);
    Ok(crate::js::number(cooldown))
}

/// Shared decision logic for `checkFallbackError` / `applyErrorState`.
fn fallback_decision(
    status: &Value,
    error_text: &Value,
    backoff_level: &Value,
    provider: &Value,
) -> Result<Value, String> {
    // lowerError
    let lower: Vec<u16> = if !js_truthy(error_text) {
        vec![]
    } else if js_typeof(error_text) == "string" {
        js_lower_units(&crate::js::string_units(error_text).unwrap_or_default())
    } else {
        let json = js_json_stringify(error_text)?.ok_or_else(|| {
            "TypeError: Cannot read properties of undefined (reading 'toLowerCase')".to_string()
        })?;
        js_lower_units(&json.encode_utf16().collect::<Vec<u16>>())
    };

    for rule in ERROR_RULES {
        if let Some(p) = rule.provider
            && !strict_eq(&Value::String(p.to_string()), provider)
        {
            continue;
        }
        // Text rule.
        if let Some(text) = rule.text
            && !lower.is_empty()
        {
            let needle: Vec<u16> = text.encode_utf16().collect();
            if units_contains(&lower, &needle) {
                if rule.backoff {
                    // newLevel = Math.min(backoffLevel + 1, maxLevel)
                    let sum = js_add(backoff_level, &Value::from(1))?;
                    let new_level = js_min(js_to_number(&sum), BACKOFF_MAX_LEVEL);
                    let cooldown = quota_cooldown_from_level(new_level);
                    let mut o = Map::new();
                    o.insert("shouldFallback".into(), Value::Bool(true));
                    o.insert("cooldownMs".into(), crate::js::number(cooldown));
                    o.insert("newBackoffLevel".into(), crate::js::number(new_level));
                    return Ok(Value::Object(o));
                }
                let mut o = Map::new();
                o.insert("shouldFallback".into(), Value::Bool(true));
                o.insert("cooldownMs".into(), crate::js::number(rule.cooldown_ms));
                o.insert("modelScoped".into(), Value::Bool(rule.model_scoped));
                return Ok(Value::Object(o));
            }
        }
        // Status rule: rule.status === status (strict).
        if let Some(rs) = rule.status {
            let status_is_num =
                js_typeof(status) == "number" && crate::js::as_number(status) == Some(rs as f64);
            if status_is_num {
                if rule.backoff {
                    let sum = js_add(backoff_level, &Value::from(1))?;
                    let new_level = js_min(js_to_number(&sum), BACKOFF_MAX_LEVEL);
                    let cooldown = quota_cooldown_from_level(new_level);
                    let mut o = Map::new();
                    o.insert("shouldFallback".into(), Value::Bool(true));
                    o.insert("cooldownMs".into(), crate::js::number(cooldown));
                    o.insert("newBackoffLevel".into(), crate::js::number(new_level));
                    return Ok(Value::Object(o));
                }
                let mut o = Map::new();
                o.insert("shouldFallback".into(), Value::Bool(true));
                o.insert("cooldownMs".into(), crate::js::number(rule.cooldown_ms));
                return Ok(Value::Object(o));
            }
        }
    }
    // Request-scoped 4xx (relational compare → ToNumber; BigInt compares numerically).
    let in_4xx = rel_ge(status, 400.0) && rel_lt(status, 500.0);
    let excluded = strict_eq_num(status, 401.0)
        || strict_eq_num(status, 402.0)
        || strict_eq_num(status, 403.0)
        || strict_eq_num(status, 429.0);
    if in_4xx && !excluded {
        let mut o = Map::new();
        o.insert("shouldFallback".into(), Value::Bool(false));
        o.insert("cooldownMs".into(), crate::js::number(0.0));
        o.insert("requestScoped".into(), Value::Bool(true));
        return Ok(Value::Object(o));
    }

    let mut o = Map::new();
    o.insert("shouldFallback".into(), Value::Bool(true));
    o.insert("cooldownMs".into(), crate::js::number(TRANSIENT));
    Ok(Value::Object(o))
}

/// `status >= n` — Abstract Relational Comparison (ToNumber; BigInt numeric).
fn rel_ge(v: &Value, n: f64) -> bool {
    rel_cmp(v, n, |a, b| a >= b)
}
fn rel_lt(v: &Value, n: f64) -> bool {
    rel_cmp(v, n, |a, b| a < b)
}
fn rel_cmp(v: &Value, n: f64, f: impl Fn(f64, f64) -> bool) -> bool {
    if js_typeof(v) == "bigint" {
        let b = marker(v, "$bigint")
            .and_then(|x| x.as_str())
            .and_then(|s| s.parse::<i128>().ok())
            .map(|i| i as f64)
            .unwrap_or(f64::NAN);
        return f(b, n);
    }
    let x = js_to_number(v);
    f(x, n)
}

/// `checkFallbackError(status, errorText, backoffLevel = 0, provider = null)`.
pub fn check_fallback_error(
    status: Value,
    error_text: Value,
    backoff_level: Value,
    provider: Value,
) -> Result<Value, String> {
    let bl = if is_undef(&backoff_level) {
        Value::from(0)
    } else {
        backoff_level
    };
    let prov = if is_undef(&provider) {
        Value::Null
    } else {
        provider
    };
    fallback_decision(&status, &error_text, &bl, &prov)
}

/// `isAccountUnavailable(unavailableUntil)` — now injected.
pub fn is_account_unavailable(unavailable_until: Value, now: Value) -> Result<Value, String> {
    if !js_truthy(&unavailable_until) {
        return Ok(Value::Bool(false));
    }
    let now_ms = resolve_now(&now);
    let t = js_date_get_time(&unavailable_until)?;
    Ok(Value::Bool(t > now_ms))
}

/// `getUnavailableUntil(cooldownMs)` — now injected.
pub fn get_unavailable_until(cooldown_ms: Value, now: Value) -> Result<Value, String> {
    let now_ms = resolve_now(&now);
    let sum = js_add(&crate::js::number(now_ms), &cooldown_ms)?;
    let ms = date_from_add_result(&sum)?;
    let iso = epoch_to_iso(ms)?;
    Ok(Value::String(iso))
}

/// `new Date(x)` where x is the result of `Date.now() + cooldownMs`.
fn date_from_add_result(sum: &Value) -> Result<f64, String> {
    match js_typeof(sum) {
        "number" => Ok(time_clip(crate::js::as_number(sum).unwrap_or(f64::NAN))),
        "string" => Ok(js_date_parse_str(&js_to_string(sum))),
        "bigint" => Err("TypeError: Cannot convert a BigInt value to a number".into()),
        "undefined" => Ok(f64::NAN),
        "boolean" => Ok(if matches!(sum, Value::Bool(true)) {
            1.0
        } else {
            0.0
        }),
        "object" => {
            if sum.is_null() {
                Ok(0.0)
            } else {
                Ok(js_date_parse_str(&js_to_string(sum)))
            }
        }
        _ => Ok(f64::NAN),
    }
}

/// `getEarliestRateLimitedUntil(accounts)` — now injected.
pub fn get_earliest_rate_limited_until(accounts: Value, now: Value) -> Result<Value, String> {
    let now_ms = resolve_now(&now);
    let items = iterable_items(&accounts)?;
    let mut earliest: Option<f64> = None;
    for acc in items {
        let rl = member_read(&acc, "rateLimitedUntil")?;
        let Some(rl) = rl else { continue };
        if !js_truthy(rl) {
            continue;
        }
        let until = js_date_get_time(rl)?;
        // until <= now → skip (NaN comparison is false → does NOT skip).
        if until <= now_ms {
            continue;
        }
        // !earliest || until < earliest — JS falsy: None | 0 | NaN.
        let take = match earliest {
            None => true,
            Some(e) => e == 0.0 || e.is_nan() || until < e,
        };
        if take {
            earliest = Some(until);
        }
    }
    match earliest {
        Some(e) if !(e == 0.0 || e.is_nan()) => Ok(Value::String(epoch_to_iso(e)?)),
        _ => Ok(Value::Null),
    }
}

/// `for (const x of v)` items — arrays, strings (code points), $map/$set/
/// typed-array markers; everything else → the V8 "X is not iterable" TypeError.
fn iterable_items(v: &Value) -> Result<Vec<Value>, String> {
    match js_typeof(v) {
        "object" => {
            if v.is_null() || is_undef(v) {
                return Err("TypeError: accounts is not iterable".into());
            }
            if let Value::Array(items) = v {
                return Ok(items.clone());
            }
            if let Some(units) = crate::js::string_units(v) {
                return Ok(units_to_codepoints(&units));
            }
            if let Some(m) = marker(v, "$map").and_then(|m| m.as_array()) {
                return Ok(m
                    .iter()
                    .map(|pair| {
                        if let Some(arr) = pair.as_array() {
                            Value::Array(arr.clone())
                        } else {
                            Value::Null
                        }
                    })
                    .collect());
            }
            if let Some(s) = marker(v, "$set").and_then(|s| s.as_array()) {
                return Ok(s.clone());
            }
            if let Some(b) = marker(v, "$bytes").or_else(|| marker(v, "$buffer"))
                && let Some(arr) = b.as_array()
            {
                return Ok(arr.clone());
            }
            Err("TypeError: accounts is not iterable".into())
        }
        "string" => Ok(units_to_codepoints(
            &crate::js::string_units(v).unwrap_or_default(),
        )),
        _ => Err("TypeError: accounts is not iterable".into()),
    }
}

/// String iteration yields code points (astral = one element).
fn units_to_codepoints(units: &[u16]) -> Vec<Value> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < units.len() {
        let u = units[i];
        if (0xD800..=0xDBFF).contains(&u)
            && i + 1 < units.len()
            && (0xDC00..=0xDFFF).contains(&units[i + 1])
        {
            let cp = 0x10000 + (((u as u32) - 0xD800) << 10) + (units[i + 1] as u32 - 0xDC00);
            if let Some(c) = char::from_u32(cp) {
                out.push(Value::String(c.to_string()));
            } else {
                out.push(serde_json::json!({ "$utf16": [u, units[i + 1]] }));
            }
            i += 2;
        } else {
            // Lone surrogate or BMP char.
            if (0xD800..=0xDFFF).contains(&u) {
                out.push(serde_json::json!({ "$utf16": [u] }));
            } else {
                out.push(Value::String(String::from_utf16_lossy(&[u])));
            }
            i += 1;
        }
    }
    out
}

/// `formatRetryAfter(rateLimitedUntil)` — now injected.
pub fn format_retry_after(rate_limited_until: Value, now: Value) -> Result<Value, String> {
    if !js_truthy(&rate_limited_until) {
        return Ok(Value::String(String::new()));
    }
    let now_ms = resolve_now(&now);
    let t = js_date_get_time(&rate_limited_until)?;
    let diff_ms = t - now_ms;
    if diff_ms <= 0.0 {
        return Ok(Value::String("reset after 0s".into()));
    }
    let total_sec = js_ceil(diff_ms / 1000.0);
    let h = js_floor(total_sec / 3600.0);
    let m = js_floor(js_fmod(total_sec, 3600.0) / 60.0);
    let s = js_fmod(total_sec, 60.0);
    let mut parts: Vec<String> = vec![];
    if h > 0.0 {
        parts.push(format!("{}h", crate::js::number_to_string(h)));
    }
    if m > 0.0 {
        parts.push(format!("{}m", crate::js::number_to_string(m)));
    }
    if s > 0.0 || parts.is_empty() {
        parts.push(format!("{}s", crate::js::number_to_string(s)));
    }
    Ok(Value::String(format!("reset after {}", parts.join(" "))))
}

fn js_ceil(x: f64) -> f64 {
    x.ceil()
}
fn js_floor(x: f64) -> f64 {
    x.floor()
}
fn js_fmod(a: f64, b: f64) -> f64 {
    a % b
}

/// `getModelLockKey(model)` → string (possibly `$utf16` marker).
pub fn get_model_lock_key(model: Value) -> Result<Value, String> {
    if !js_truthy(&model) {
        return Ok(Value::String("modelLock___all".into()));
    }
    let mut units: Vec<u16> = "modelLock_".encode_utf16().collect();
    units.extend(js_to_string_units(&model).unwrap_or_default());
    Ok(string_value_units(units))
}

/// String Value preserving lone surrogates via `$utf16`.
fn string_value_units(units: Vec<u16>) -> Value {
    if units.iter().all(|u| *u < 0xD800 || *u > 0xDFFF) {
        Value::String(String::from_utf16_lossy(&units))
    } else {
        serde_json::json!({ "$utf16": units })
    }
}

/// `isModelLockActive(connection, model)` — now injected.
pub fn is_model_lock_active(connection: Value, model: Value, now: Value) -> Result<Value, String> {
    let key_units = lock_key_units(&model);
    let key_lossy = String::from_utf16_lossy(&key_units);
    let all_key = "modelLock___all";
    // connection[key] || connection[MODEL_LOCK_ALL]
    let first = member_read_units(&connection, &key_units, &key_lossy)?;
    let expiry = match first {
        Some(v) if js_truthy(v) => Some(v.clone()),
        _ => member_read(&connection, all_key)?.cloned(),
    };
    let Some(expiry) = expiry else {
        return Ok(Value::Bool(false));
    };
    if !js_truthy(&expiry) {
        return Ok(Value::Bool(false));
    }
    let now_ms = resolve_now(&now);
    let t = js_date_get_time(&expiry)?;
    Ok(Value::Bool(t > now_ms))
}

fn lock_key_units(model: &Value) -> Vec<u16> {
    if !js_truthy(model) {
        return "modelLock___all".encode_utf16().collect();
    }
    let mut units: Vec<u16> = "modelLock_".encode_utf16().collect();
    units.extend(js_to_string_units(model).unwrap_or_default());
    units
}

/// `connection[key]` with a possibly-ill-formed key (unit comparison).
fn member_read_units<'a>(
    v: &'a Value,
    key_units: &[u16],
    key_lossy: &str,
) -> Result<Option<&'a Value>, String> {
    match js_typeof(v) {
        "object" if v.is_null() => Err(format!(
            "TypeError: Cannot read properties of null (reading '{key_lossy}')"
        )),
        "undefined" => Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{key_lossy}')"
        )),
        "object" => Ok(prop_units(v, key_units)),
        _ => Ok(None),
    }
}

/// `getEarliestModelLockUntil(connection)` — now injected.
pub fn get_earliest_model_lock_until(connection: Value, now: Value) -> Result<Value, String> {
    if !js_truthy(&connection) {
        return Ok(Value::Null);
    }
    let now_ms = resolve_now(&now);
    let mut earliest: Option<f64> = None;
    for (key, val) in object_entries(&connection) {
        let ku: Vec<u16> = key.encode_utf16().collect();
        let prefix: Vec<u16> = "modelLock_".encode_utf16().collect();
        if !units_starts_with(&ku, &prefix) || !js_truthy(&val) {
            continue;
        }
        let t = js_date_get_time(&val)?;
        if t <= now_ms {
            continue;
        }
        let take = match earliest {
            None => true,
            Some(e) => e == 0.0 || e.is_nan() || t < e,
        };
        if take {
            earliest = Some(t);
        }
    }
    match earliest {
        Some(e) if !(e == 0.0 || e.is_nan()) => Ok(Value::String(epoch_to_iso(e)?)),
        _ => Ok(Value::Null),
    }
}

fn units_starts_with(units: &[u16], prefix: &[u16]) -> bool {
    units.len() >= prefix.len() && units[..prefix.len()] == prefix[..]
}

/// `Object.entries(v)` own enumerable pairs in JS key order.
/// Strings contribute index entries; other primitives contribute none.
fn object_entries(v: &Value) -> Vec<(String, Value)> {
    match js_typeof(v) {
        "object" => {
            if v.is_null() || is_undef(v) {
                return vec![];
            }
            if is_markerish(v) {
                return vec![];
            }
            own_pairs(v)
        }
        "string" => {
            let units = crate::js::string_units(v).unwrap_or_default();
            units
                .iter()
                .enumerate()
                .map(|(i, u)| {
                    let val = if (0xD800..=0xDFFF).contains(u) {
                        serde_json::json!({ "$utf16": [*u] })
                    } else {
                        Value::String(String::from_utf16_lossy(&[*u]))
                    };
                    (i.to_string(), val)
                })
                .collect()
        }
        _ => vec![],
    }
}

/// `buildModelLockUpdate(model, cooldownMs)` — now injected.
pub fn build_model_lock_update(
    model: Value,
    cooldown_ms: Value,
    now: Value,
) -> Result<Value, String> {
    let key_units = lock_key_units(&model);
    let now_ms = resolve_now(&now);
    let sum = js_add(&crate::js::number(now_ms), &cooldown_ms)?;
    let ms = date_from_add_result(&sum)?;
    let iso = epoch_to_iso(ms)?;
    // Emit $utf16obj when the key isn't well-formed UTF-8.
    let key_str = String::from_utf16(&key_units);
    match key_str {
        Ok(k) => {
            let mut o = Map::new();
            o.insert(k, Value::String(iso));
            Ok(Value::Object(o))
        }
        Err(_) => Ok(serde_json::json!({
            "$utf16obj": [[key_units, iso]]
        })),
    }
}

/// `buildClearModelLocksUpdate(connection)`.
pub fn build_clear_model_locks_update(connection: Value) -> Result<Value, String> {
    // Object.keys(null|undefined) throws.
    if connection.is_null() || is_undef(&connection) {
        return Err("TypeError: Cannot convert undefined or null to object".into());
    }
    let prefix: Vec<u16> = "modelLock_".encode_utf16().collect();
    let mut out = Map::new();
    for (key, _) in object_entries(&connection) {
        let ku: Vec<u16> = key.encode_utf16().collect();
        if units_starts_with(&ku, &prefix) {
            out.insert(key, Value::Null);
        }
    }
    Ok(Value::Object(out))
}

/// `filterAvailableAccounts(accounts, excludeId = null)` — now injected.
pub fn filter_available_accounts(
    accounts: Value,
    exclude_id: Value,
    now: Value,
) -> Result<Value, String> {
    let now_ms = resolve_now(&now);
    let exclude = if is_undef(&exclude_id) {
        Value::Null
    } else {
        exclude_id
    };
    let items = match &accounts {
        Value::Array(items) => items.clone(),
        // `accounts.filter` member access throws before the call for nullish.
        v if v.is_null() => {
            return Err("TypeError: Cannot read properties of null (reading 'filter')".into());
        }
        v if is_undef(v) => {
            return Err("TypeError: Cannot read properties of undefined (reading 'filter')".into());
        }
        _ => return Err("TypeError: accounts.filter is not a function".into()),
    };
    let mut out = Vec::new();
    for acc in &items {
        if js_truthy(&exclude) {
            let id = member_read(acc, "id")?;
            if let Some(id) = id
                && strict_eq(id, &exclude)
            {
                continue;
            }
        }
        let rl = member_read(acc, "rateLimitedUntil")?;
        if let Some(rl) = rl
            && js_truthy(rl)
        {
            let until = js_date_get_time(rl)?;
            if until > now_ms {
                continue;
            }
        }
        out.push(acc.clone());
    }
    Ok(Value::Array(out))
}

/// `resetAccountState(account)`.
pub fn reset_account_state(account: Value) -> Result<Value, String> {
    if !js_truthy(&account) {
        return Ok(account);
    }
    Ok(spread_with_overrides(
        &account,
        &[
            ("rateLimitedUntil", Value::Null),
            ("backoffLevel", crate::js::number(0.0)),
            ("lastError", Value::Null),
            ("status", Value::String("active".into())),
        ],
    ))
}

/// `applyErrorState(account, status, errorText)` — now injected.
pub fn apply_error_state(
    account: Value,
    status: Value,
    error_text: Value,
    now: Value,
) -> Result<Value, String> {
    if !js_truthy(&account) {
        return Ok(account);
    }
    let backoff_level = match member_read(&account, "backoffLevel")? {
        Some(v) if js_truthy(v) => v.clone(),
        _ => crate::js::number(0.0),
    };
    // checkFallbackError(status, errorText, backoffLevel) — provider defaults null.
    let fb = fallback_decision(&status, &error_text, &backoff_level, &Value::Null)?;
    let cooldown_ms = safe_prop(&fb, "cooldownMs").cloned().unwrap_or(Value::Null);
    let new_backoff = match safe_prop(&fb, "newBackoffLevel") {
        Some(v) if !is_nullish(v) => v.clone(),
        _ => backoff_level.clone(),
    };
    let now_ms = resolve_now(&now);
    let rate_limited = if js_to_number(&cooldown_ms) > 0.0 {
        let sum = js_add(&crate::js::number(now_ms), &cooldown_ms)?;
        let ms = date_from_add_result(&sum)?;
        Value::String(epoch_to_iso(ms)?)
    } else {
        Value::Null
    };
    let timestamp = epoch_to_iso(now_ms)?;
    let mut last_error = Map::new();
    last_error.insert("status".into(), status);
    last_error.insert("message".into(), error_text);
    last_error.insert("timestamp".into(), Value::String(timestamp));
    Ok(spread_with_overrides(
        &account,
        &[
            ("rateLimitedUntil", rate_limited),
            ("backoffLevel", new_backoff),
            ("lastError", Value::Object(last_error)),
            ("status", Value::String("error".into())),
        ],
    ))
}
