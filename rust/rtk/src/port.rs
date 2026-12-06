//! The Rust port of `open-sse/rtk/` (root files only; `filters/`,
//! `autodetect.js` and `systemInject.js` have dedicated crates).
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::Value;

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => {
            if let Some(f) = js_bridge::js::as_number(v) {
                return f != 0.0 && !f.is_nan();
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return !u.is_empty();
            }
            !is_undef(v)
        }
    }
}

fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key).filter(|x| !is_undef(x)),
        _ => None,
    }
}

fn func_marker(name: &str) -> Value {
    serde_json::json!({ "$function": name })
}

fn is_func_marker(v: &Value) -> Option<String> {
    v.as_object().and_then(|o| {
        if o.len() == 1 {
            o.get("$function")?.as_str().map(str::to_string)
        } else {
            None
        }
    })
}

/// JS `String(v)` / template-literal coercion.
fn js_to_string(v: &Value) -> String {
    if is_undef(v) {
        return "undefined".to_string();
    }
    if let Some(name) = is_func_marker(v) {
        return format!("function {name}() {{ [native code] }}");
    }
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if x.is_null() || is_undef(x) {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            if o.len() == 1 {
                if let Some(x) = js_bridge::js::as_number(v) {
                    return js_bridge::js::number_to_string(x);
                }
                if let Some(u) = js_bridge::js::string_units(v) {
                    return String::from_utf16_lossy(&u);
                }
            }
            "[object Object]".to_string()
        }
    }
}

/// JS `Number(v)` (ToNumber) — the subset JSON values reach.
fn js_to_number(v: &Value) -> f64 {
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
        Value::String(s) => js_string_to_number(s),
        Value::Array(a) => {
            // Array → join(",") → ToNumber; empty array → "" → 0.
            if a.is_empty() {
                return 0.0;
            }
            let joined = a
                .iter()
                .map(|x| {
                    if x.is_null() || is_undef(x) {
                        String::new()
                    } else {
                        js_to_string(x)
                    }
                })
                .collect::<Vec<_>>()
                .join(",");
            js_string_to_number(&joined)
        }
        _ => f64::NAN,
    }
}

/// JS string→number: trim JS whitespace, `""`→0, `Infinity`, hex `0x`,
/// otherwise a full-string decimal parse.
fn js_string_to_number(s: &str) -> f64 {
    let t = s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    let body = t.strip_prefix('+').unwrap_or(t);
    if let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        if !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return i64::from_str_radix(hex, 16)
                .map(|v| v as f64)
                .unwrap_or(f64::NAN);
        }
        return f64::NAN;
    }
    // Decimal: optional sign, digits with optional fraction/exponent — the
    // whole trimmed string must match JS's StrDecimalLiteral grammar.
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let mut digits = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        digits += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return f64::NAN;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let mut ed = 0;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            ed += 1;
        }
        if ed == 0 {
            return f64::NAN;
        }
    }
    if i != b.len() {
        return f64::NAN;
    }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// `a > b` with JS relational semantics (ToNumber both sides; NaN → false).
fn js_gt(a: &Value, b: &Value) -> bool {
    let (x, y) = (js_to_number(a), js_to_number(b));
    x > y
}

/// `a >= b` with JS relational semantics.
fn js_ge(a: &Value, b: &Value) -> bool {
    let (x, y) = (js_to_number(a), js_to_number(b));
    x >= y
}

/// ECMAScript `Number.prototype.toFixed(f)` — exact binary→decimal
/// expansion, half away from zero on magnitude; negative sign preserved even
/// when the rounded result is zero.
fn js_to_fixed(x: f64, f: usize) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    if x.abs() >= 1e21 {
        return js_bridge::js::number_to_string(x);
    }
    let neg = x < 0.0;
    let ax = x.abs();
    let bits = ax.to_bits();
    let raw_exp = ((bits >> 52) & 0x7ff) as i64;
    let frac = bits & ((1u64 << 52) - 1);
    let (m, e) = if raw_exp == 0 {
        (frac, -1074i64)
    } else {
        (frac | (1u64 << 52), raw_exp - 1075)
    };
    let scale: u128 = 10u128.pow(f as u32);
    let cents = if e >= 0 {
        (m as u128) * scale * (1u128 << e as usize)
    } else {
        let num = (m as u128) * scale;
        let k = (-e) as u32;
        if k >= 128 {
            0
        } else {
            let den = 1u128 << k;
            let q = num / den;
            let r = num % den;
            q + u128::from(r >= (den >> 1))
        }
    };
    let dollars = cents / scale;
    let frac_part = cents % scale;
    let body = if f == 0 {
        format!("{dollars}")
    } else {
        format!("{dollars}.{:0width$}", frac_part, width = f)
    };
    if neg { format!("-{body}") } else { body }
}

/// `x || 0` — falsy → number 0, otherwise the raw value.
fn or_zero(v: Option<&Value>) -> Value {
    match v {
        Some(x) if js_truthy(x) => x.clone(),
        _ => Value::Number(serde_json::Number::from(0)),
    }
}

// ---------------------------------------------------------------------------
// index.js — compressMessages is js_only (in-place mutation + filter fns).
// ---------------------------------------------------------------------------

/// Port of `formatRtkLog` (`open-sse/rtk/index.js:149`).
pub fn format_rtk_log(stats: serde_json::Value) -> Result<serde_json::Value, String> {
    // `if (!stats || !stats.hits || stats.hits.length === 0) return null;`
    if !js_truthy(&stats) {
        return Ok(Value::Null);
    }
    let hits = match prop(&stats, "hits") {
        Some(h) if js_truthy(h) => h,
        _ => return Ok(Value::Null),
    };
    // `stats.hits.length === 0` — strict equality; arrays use their real
    // length, other values read an own `length` prop that must be number 0.
    let len_is_zero = match hits {
        Value::Array(a) => a.is_empty(),
        _ => matches!(
            prop(hits, "length"),
            Some(Value::Number(n)) if n.as_f64() == Some(0.0)
        ),
    };
    if len_is_zero {
        return Ok(Value::Null);
    }
    // `stats.hits.map` exists only on real arrays.
    let hits_arr = match hits {
        Value::Array(a) => a,
        _ => {
            return Err("TypeError: stats.hits.map is not a function".to_string());
        }
    };

    let bytes_before = prop(&stats, "bytesBefore")
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined);
    let bytes_after = prop(&stats, "bytesAfter")
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined);
    let saved_num = js_to_number(&bytes_before) - js_to_number(&bytes_after);
    let saved = if saved_num.is_nan() {
        f64::NAN
    } else {
        saved_num
    };
    // `stats.bytesBefore > 0 ? ((saved / bytesBefore) * 100).toFixed(1) : "0"`
    let pct = if js_gt(&bytes_before, &Value::Number(serde_json::Number::from(0))) {
        let q = (saved / js_to_number(&bytes_before)) * 100.0;
        js_to_fixed(q, 1)
    } else {
        "0".to_string()
    };

    // `stats.hits.map(h => h.filter)` — null/undefined elements throw.
    let mut filters: Vec<Value> = Vec::new();
    for h in hits_arr {
        if h.is_null() || is_undef(h) {
            let kind = if h.is_null() { "null" } else { "undefined" };
            return Err(format!(
                "TypeError: Cannot read properties of {kind} (reading 'filter')"
            ));
        }
        // `h.filter` on an array resolves to Array.prototype.filter.
        let f = if matches!(h, Value::Array(_)) {
            func_marker("filter")
        } else {
            prop(h, "filter")
                .cloned()
                .unwrap_or_else(js_bridge::js::undefined)
        };
        // `new Set(...)`: SameValueZero dedup — primitives by value (NaN
        // included), objects/arrays/markers by identity (never dedup).
        let dup = filters.iter().any(|e| same_value_zero(e, &f));
        if !dup {
            filters.push(f);
        }
    }
    // `Array.from(set).join(",")` — null/undefined elements → "".
    let joined = filters
        .iter()
        .map(|f| {
            if f.is_null() || is_undef(f) {
                String::new()
            } else {
                js_to_string(f)
            }
        })
        .collect::<Vec<_>>()
        .join(",");

    let hits_len_disp = js_to_string(&Value::Number(
        serde_json::Number::from_f64(hits_arr.len() as f64).unwrap_or(serde_json::Number::from(0)),
    ));
    Ok(Value::String(format!(
        "[RTK] saved {}B / {}B ({}%) via [{}] hits={}",
        js_to_string(&number_value(saved)),
        js_to_string(&bytes_before),
        pct,
        joined,
        hits_len_disp
    )))
}

fn number_value(x: f64) -> Value {
    serde_json::Number::from_f64(x)
        .map(Value::Number)
        .unwrap_or_else(|| Value::String(js_bridge::js::number_to_string(x)))
}

/// Set's SameValueZero: NaN equals NaN; +0/-0 equal; objects by identity
/// (JSON trees have no shared refs, so objects never dedup).
fn same_value_zero(a: &Value, b: &Value) -> bool {
    if is_undef(a) && is_undef(b) {
        return true;
    }
    if let (Some(x), Some(y)) = (is_func_marker(a), is_func_marker(b)) {
        return x == y;
    }
    if let (Some(x), Some(y)) = (js_bridge::js::string_units(a), js_bridge::js::string_units(b)) {
        // $utf16-marked lone-surrogate strings dedup by code units.
        if matches!(a, Value::Object(_)) && matches!(b, Value::Object(_)) {
            return x == y;
        }
    }
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (
                x.as_f64().unwrap_or(f64::NAN),
                y.as_f64().unwrap_or(f64::NAN),
            );
            x == y || (x.is_nan() && y.is_nan())
        }
        (Value::String(x), Value::String(y)) => x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Null, Value::Null) => true,
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// headroom.js
// ---------------------------------------------------------------------------

/// Port of `formatHeadroomLog` (`open-sse/rtk/headroom.js:526`).
pub fn format_headroom_log(stats: serde_json::Value) -> Result<serde_json::Value, String> {
    if !js_truthy(&stats) {
        return Ok(Value::Null);
    }
    let before = or_zero(prop(&stats, "tokens_before"));
    let after = or_zero(prop(&stats, "tokens_after"));
    let delta = or_zero(prop(&stats, "tokens_saved"));
    // `before > 0 ? ((delta / before) * 100).toFixed(1) : "0"`
    let pct = if js_gt(&before, &Value::Number(serde_json::Number::from(0))) {
        let q = (js_to_number(&delta) / js_to_number(&before)) * 100.0;
        js_to_fixed(q, 1)
    } else {
        "0".to_string()
    };
    let after_part = if js_truthy(&after) {
        format!(" after={}", js_to_string(&after))
    } else {
        String::new()
    };
    let msg = format!(
        "reported token delta={} before={}{} ({}%)",
        js_to_string(&delta),
        js_to_string(&before),
        after_part,
        pct
    );
    Ok(Value::String(msg.trim().to_string()))
}

/// Port of `formatHeadroomSizeLog` (`open-sse/rtk/headroom.js:535`).
pub fn format_headroom_size_log(
    diagnostics: serde_json::Value,
) -> Result<serde_json::Value, String> {
    // `diagnostics?.before` / `?.after` — primitives read as undefined.
    let before = prop(&diagnostics, "before").cloned().unwrap_or(Value::Null);
    let after = prop(&diagnostics, "after").cloned().unwrap_or(Value::Null);
    if !js_truthy(&before) || !js_truthy(&after) {
        return Ok(Value::String(String::new()));
    }
    let bb = prop(&before, "bodyBytes")
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined);
    let ab = prop(&after, "bodyBytes")
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined);
    let mb = prop(&before, "messageBytes")
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined);
    let ma = prop(&after, "messageBytes")
        .cloned()
        .unwrap_or_else(js_bridge::js::undefined);
    let tb = or_zero(prop(&before, "toolSchemaBytes"));
    let ta = or_zero(prop(&after, "toolSchemaBytes"));
    let hb = or_zero(prop(&before, "toolHistoryBytes"));
    let ha = or_zero(prop(&after, "toolHistoryBytes"));

    // `before.bodyBytes > 0 ? (((bb - ab) / bb) * 100).toFixed(1) : "0.0"`
    let effective = if js_gt(&bb, &Value::Number(serde_json::Number::from(0))) {
        let q = ((js_to_number(&bb) - js_to_number(&ab)) / js_to_number(&bb)) * 100.0;
        js_to_fixed(q, 1)
    } else {
        "0.0".to_string()
    };
    Ok(Value::String(format!(
        "body={}B→{}B messages={}B→{}B tools={}B→{}B toolHistory={}B→{}B effective={}%",
        js_to_string(&bb),
        js_to_string(&ab),
        js_to_string(&mb),
        js_to_string(&ma),
        js_to_string(&tb),
        js_to_string(&ta),
        js_to_string(&hb),
        js_to_string(&ha),
        effective
    )))
}

/// Port of `isHeadroomPhantomSavings` (`open-sse/rtk/headroom.js:545`).
pub fn is_headroom_phantom_savings(
    stats: serde_json::Value,
    diagnostics: serde_json::Value,
    min_shrink_ratio: serde_json::Value,
) -> Result<serde_json::Value, String> {
    // `minShrinkRatio = 0.05` default applies to `undefined` only.
    let msr = if is_undef(&min_shrink_ratio) {
        0.05
    } else {
        js_to_number(&min_shrink_ratio)
    };
    // `!stats?.tokens_saved || stats.tokens_saved <= 0` → false.
    let saved = match prop(&stats, "tokens_saved") {
        Some(v) => v,
        None => return Ok(Value::Bool(false)),
    };
    if !js_truthy(saved) {
        return Ok(Value::Bool(false));
    }
    // `tokens_saved <= 0` — NaN compares false and proceeds.
    if js_to_number(saved) <= 0.0 {
        return Ok(Value::Bool(false));
    }
    // `diagnostics?.before?.[key] || 0` / `?.after?.[key] || 0`
    let diag_before = prop(&diagnostics, "before");
    let diag_after = prop(&diagnostics, "after");
    for key in ["bodyBytes", "messageBytes"] {
        let b = or_zero(diag_before.and_then(|d| prop(d, key)));
        let a = or_zero(diag_after.and_then(|d| prop(d, key)));
        // `before > 0 && after > 0 && after >= before * (1 - minShrinkRatio)`
        let rhs = Value::Number(
            serde_json::Number::from_f64(js_to_number(&b) * (1.0 - msr))
                .unwrap_or(serde_json::Number::from(0)),
        );
        if !(js_gt(&b, &Value::Number(serde_json::Number::from(0)))
            && js_gt(&a, &Value::Number(serde_json::Number::from(0)))
            && js_ge(&a, &rhs))
        {
            return Ok(Value::Bool(false));
        }
    }
    Ok(Value::Bool(true))
}

// ---------------------------------------------------------------------------
// pxpipe.js — compressWithPxpipe is js_only (async transform + timers).
// ---------------------------------------------------------------------------

/// Port of `formatPxpipeLog` (`open-sse/rtk/pxpipe.js:100`).
pub fn format_pxpipe_log(summary: serde_json::Value) -> Result<serde_json::Value, String> {
    if !js_truthy(&summary) {
        return Ok(Value::Null);
    }
    let applied = prop(&summary, "applied");
    if !applied.is_some_and(js_truthy) {
        return Ok(Value::Null);
    }
    let get = |k: &str| -> String {
        match prop(&summary, k) {
            Some(v) => js_to_string(v),
            None => "undefined".to_string(),
        }
    };
    Ok(Value::String(format!(
        "imaged {}ch → {} image(s) | est {}→{} tokens (-{}%) | {}ms",
        get("imagedChars"),
        get("imageCount"),
        get("tokensBeforeEst"),
        get("tokensAfterEst"),
        get("savedPct"),
        get("durationMs")
    )))
}

// ---------------------------------------------------------------------------
// js_only stubs — these stay in JS (see rust-anything.json reasons).
// ---------------------------------------------------------------------------

/// Port of `autoDetectFilter` — js_only (returns a JS filter function).
pub fn auto_detect_filter(text: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &text;
    Err("js_only: autoDetectFilter returns a JS filter function; name detection lives in rust/rtk-autodetect".into())
}

/// Port of `injectCustomPrompt` — js_only (mutates body in place).
pub fn inject_custom_prompt(
    body: serde_json::Value,
    format: serde_json::Value,
    text: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&body, &format, &text);
    Err("js_only: injectCustomPrompt mutates body via injectSystemPrompt edit replay".into())
}

/// Port of `compressWithHeadroom` — js_only (fetch + body mutation).
pub async fn compress_with_headroom(
    body: &mut serde_json::Value,
    arg1: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (&body, &arg1);
    Err("js_only: compressWithHeadroom POSTs to the Headroom proxy and mutates body".into())
}

/// Port of `compressWithPxpipe` — js_only (async transform + timers).
pub async fn compress_with_pxpipe(
    body: serde_json::Value,
    arg1: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (&body, &arg1);
    Err("js_only: compressWithPxpipe runs an injected async transform with a timeout race".into())
}

/// Port of `resolveFilter` — js_only (returns a function reference).
pub fn resolve_filter(name: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &name;
    Err("js_only: resolveFilter returns a JS filter function or null".into())
}

/// Port of `allFilters` — js_only (returns the function registry).
pub fn all_filters() -> Result<serde_json::Value, String> {
    Err("js_only: allFilters returns the REGISTRY map of JS filter functions".into())
}
