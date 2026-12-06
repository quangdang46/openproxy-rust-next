//! The Rust port of `open-sse/utils/error.js` (pure half).
//!
//! `buildErrorBody`: ERROR_TYPES/DEFAULT_ERROR_MESSAGES lookup with JS
//! property-key coercion on `statusCode` and `||` fallback on `message`.
//! All other exports stay JS (`js_only`: Response objects, async writer,
//! executor.parseError, Date.now).

#![forbid(unsafe_code)]

use serde_json::Value;
use std::sync::LazyLock;

static ERROR_TYPES: LazyLock<Vec<(&'static str, &'static str, &'static str)>> =
    LazyLock::new(|| {
        vec![
            ("400", "invalid_request_error", "bad_request"),
            ("401", "authentication_error", "invalid_api_key"),
            ("402", "billing_error", "payment_required"),
            ("403", "permission_error", "insufficient_quota"),
            ("404", "invalid_request_error", "model_not_found"),
            ("406", "invalid_request_error", "model_not_supported"),
            ("429", "rate_limit_error", "rate_limit_exceeded"),
            ("500", "server_error", "internal_server_error"),
            ("502", "server_error", "bad_gateway"),
            ("503", "server_error", "service_unavailable"),
            ("504", "server_error", "gateway_timeout"),
        ]
    });

static DEFAULT_ERROR_MESSAGES: LazyLock<Vec<(&'static str, &'static str)>> = LazyLock::new(|| {
    vec![
        ("400", "Bad request"),
        ("401", "Invalid API key provided"),
        ("402", "Payment required"),
        ("403", "You exceeded your current quota"),
        ("404", "Model not found"),
        ("406", "Model not supported"),
        ("429", "Rate limit exceeded"),
        ("500", "Internal server error"),
        ("502", "Bad gateway - upstream provider error"),
        ("503", "Service temporarily unavailable"),
        ("504", "Gateway timeout"),
    ]
});

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn js_truthy(v: &Value) -> bool {
    if is_undef(v) {
        return false;
    }
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|x| x != 0.0 && !x.is_nan()).unwrap_or(false),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(o) => {
            if o.contains_key("$num")
                && let Some(n) = js_bridge::js::as_number(v)
            {
                return n != 0.0 && !n.is_nan();
            }
            true
        }
    }
}

/// JS `ToPropertyKey` → string for plain JSON values.
fn to_key_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN))
            }
        }
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if is_undef(x) || matches!(x, Value::Null) {
                    String::new()
                } else {
                    to_key_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => {
            if let Some(n) = js_bridge::js::as_number(v) {
                js_bridge::js::number_to_string(n)
            } else if let Some(units) = js_bridge::js::string_units(v) {
                String::from_utf16_lossy(&units).to_string()
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// JS `Number(str)` — trim JS whitespace, empty→0, Infinity (exact case),
/// 0x/0X/0o/0O/0b/0B radix literals, decimal with optional exponent.
/// A leading sign is NOT allowed before radix literals (`"-0x10"` → NaN).
fn js_str_to_number(s: &str) -> f64 {
    const WS: &[char] = &[
        ' ', '\t', '\n', '\r', '\u{0b}', '\u{0c}', '\u{a0}', '\u{1680}', '\u{2000}', '\u{2001}',
        '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}', '\u{2008}',
        '\u{2009}', '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}',
        '\u{feff}',
    ];
    let t = s.trim_matches(|c| WS.contains(&c));
    if t.is_empty() {
        return 0.0;
    }
    let had_sign = t.starts_with('-') || t.starts_with('+');
    let (sign, rest) = match t.strip_prefix('-') {
        Some(r) => (-1.0f64, r),
        None => (1.0, t.strip_prefix('+').unwrap_or(t)),
    };
    // Radix literals: any sign is not permitted ("-0x10"/"+0x10" → NaN in JS).
    let is_radix = ["0x", "0X", "0o", "0O", "0b", "0B"]
        .iter()
        .any(|p| rest.starts_with(p));
    if had_sign && is_radix {
        return f64::NAN;
    }
    // JS accepts only the exact casing "Infinity" (after optional sign).
    if rest == "Infinity" {
        return sign * f64::INFINITY;
    }
    let lower = rest.to_ascii_lowercase();
    let (radix, digits) = if let Some(d) = lower.strip_prefix("0x") {
        (16, d)
    } else if let Some(d) = lower.strip_prefix("0o") {
        (8, d)
    } else if let Some(d) = lower.strip_prefix("0b") {
        (2, d)
    } else {
        (10, rest)
    };
    if radix != 10 {
        if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
            return f64::NAN;
        }
        // u128 covers ≤32 hex digits exactly; longer literals fall back to
        // f64 accumulation (still finite where f64 can represent it).
        if let Ok(v) = u128::from_str_radix(digits, radix) {
            return sign * v as f64;
        }
        let mut acc = 0.0f64;
        for c in digits.chars() {
            acc = acc * radix as f64 + c.to_digit(radix).unwrap() as f64;
        }
        return sign * acc;
    }
    // Decimal: [0-9]* '.'? [0-9]* with optional [eE][+-]?[0-9]+
    let bytes = rest.as_bytes();
    let mut i = 0;
    let mut saw_digit = false;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
        saw_digit = true;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
            saw_digit = true;
        }
    }
    if !saw_digit {
        return f64::NAN;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let exp_start = j;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j == exp_start {
            return f64::NAN; // exponent marker without digits
        }
        i = j;
    }
    if i != bytes.len() {
        return f64::NAN;
    }
    sign * rest.parse::<f64>().unwrap_or(f64::NAN)
}

/// JS `ToNumber` for arbitrary JSON-representable values.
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
            // ToNumber(array) → ToNumber(ToString(array)) → join(",")
            let joined = items
                .iter()
                .map(|x| match x {
                    Value::Null => String::new(),
                    Value::String(s) => s.clone(),
                    Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
                    Value::Bool(b) => b.to_string(),
                    Value::Array(_) | Value::Object(_) => {
                        // nested toString is complex; JSON-ish approximation
                        js_bridge::js::to_json(x).unwrap_or_default()
                    }
                })
                .collect::<Vec<_>>()
                .join(",");
            js_str_to_number(&joined)
        }
        Value::Object(_) => {
            if let Some(n) = js_bridge::js::as_number(v) {
                n
            } else if let Some(units) = js_bridge::js::string_units(v) {
                js_str_to_number(&String::from_utf16_lossy(&units))
            } else {
                f64::NAN
            }
        }
    }
}

/// Port of `buildErrorBody` (`open-sse/utils/error.js:9`).
pub fn build_error_body(status_code: Value, message: Value) -> Result<Value, String> {
    let key = to_key_string(&status_code);
    let error_info = ERROR_TYPES
        .iter()
        .find(|(k, _, _)| *k == key)
        .map(|(_, t, c)| (*t, *c))
        .unwrap_or_else(|| {
            if to_number(&status_code) >= 500.0 {
                ("server_error", "internal_server_error")
            } else {
                ("invalid_request_error", "")
            }
        });
    let msg = if js_truthy(&message) {
        message
    } else {
        DEFAULT_ERROR_MESSAGES
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, m)| Value::String((*m).to_string()))
            .unwrap_or_else(|| Value::String("An error occurred".to_string()))
    };
    Ok(serde_json::json!({
        "error": {
            "message": msg,
            "type": error_info.0,
            "code": error_info.1,
        }
    }))
}
