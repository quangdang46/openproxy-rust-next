//! The Rust port of `src/sse/utils/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::Value;

/// JS ToString for template literals / String().
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                other => js_to_string(other),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// JS Number::toString for the magnitudes budgets take.
fn js_number_to_string(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n == f64::INFINITY {
        return "Infinity".to_string();
    }
    if n == f64::NEG_INFINITY {
        return "-Infinity".to_string();
    }
    if n == 0.0 {
        return "0".to_string();
    }
    if n.fract() == 0.0 && n.abs() < 1e21 {
        return format!("{}", n as i64);
    }
    let s = format!("{n}");
    // Rust prints "1e21" style differently; budgets stay small, keep it simple.
    s
}

/// JS ToNumber for `>=` comparisons and arithmetic.
fn js_to_f64(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                Some(0.0)
            } else {
                t.parse::<f64>().ok()
            }
        }
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        Value::Null => Some(0.0),
        Value::Array(a) => {
            let joined = a
                .iter()
                .map(|x| match x {
                    Value::Null => String::new(),
                    other => js_to_string(other),
                })
                .collect::<Vec<_>>()
                .join(",");
            if joined.is_empty() {
                Some(0.0)
            } else {
                joined.trim().parse::<f64>().ok()
            }
        }
        Value::Object(_) => None,
    }
}

fn field<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.get(key)
}

/// Port of `fmtThink` (`src/sse/utils/logger.js:47`).
pub fn fmt_think(intent: Value) -> Result<Value, String> {
    // `if (!intent || !intent.mode) return null`
    let falsy = match &intent {
        Value::Null => true,
        Value::Bool(b) => !*b,
        Value::Number(n) => n.as_f64() == Some(0.0),
        Value::String(s) => s.is_empty(),
        _ => false,
    };
    if falsy {
        return Ok(Value::Null);
    }
    let mode = field(&intent, "mode");
    let mode_falsy = match mode {
        None | Some(Value::Null) => true,
        Some(Value::Bool(b)) => !*b,
        Some(Value::Number(n)) => n.as_f64() == Some(0.0),
        Some(Value::String(s)) => s.is_empty(),
        _ => false,
    };
    if mode_falsy {
        return Ok(Value::Null);
    }
    let mode_str = mode.and_then(Value::as_str).unwrap_or("");
    match mode_str {
        "none" => Ok(Value::String("off".to_string())),
        "auto" => Ok(Value::String("auto".to_string())),
        "budget" => {
            let budget = field(&intent, "budget");
            let n = budget.and_then(js_to_f64);
            if let Some(b) = n
                && b >= 1000.0
            {
                // Math.round(b / 1000) + "k" — round half up; budgets are
                // positive here so f64::round matches.
                return Ok(Value::String(format!("{}k", (b / 1000.0).round() as i64)));
            }
            Ok(Value::String(js_to_string_budget(budget)))
        }
        "level" => Ok(field(&intent, "level").cloned().unwrap_or(Value::Null)),
        _ => Ok(Value::Null),
    }
}

fn js_to_string_budget(v: Option<&Value>) -> String {
    match v {
        None => "undefined".to_string(),
        Some(x) => js_to_string(x),
    }
}

/// Port of `maskKey` (`src/sse/utils/logger.js:114`).
pub fn mask_key(key: Value) -> Result<Value, String> {
    // `if (!key || key.length < 8) return "***"`
    let falsy = match &key {
        Value::Null => true,
        Value::Bool(b) => !*b,
        Value::Number(n) => n.as_f64() == Some(0.0),
        Value::String(s) => s.is_empty(),
        _ => false,
    };
    if falsy {
        return Ok(Value::String("***".to_string()));
    }
    match &key {
        Value::String(s) => {
            let units: Vec<u16> = s.encode_utf16().collect();
            if units.len() < 8 {
                return Ok(Value::String("***".to_string()));
            }
            let head = String::from_utf16_lossy(&units[..4]);
            let tail = String::from_utf16_lossy(&units[units.len() - 4..]);
            Ok(Value::String(format!("{head}...{tail}")))
        }
        Value::Array(a) => {
            // Array.prototype.length is the element count; slice() returns a
            // sub-array whose template-string form joins with ",".
            if a.len() < 8 {
                return Ok(Value::String("***".to_string()));
            }
            let head = js_to_string(&Value::Array(a[..4].to_vec()));
            let tail = js_to_string(&Value::Array(a[a.len() - 4..].to_vec()));
            Ok(Value::String(format!("{head}...{tail}")))
        }
        _ => Err("key.slice is not a function".to_string()),
    }
}
