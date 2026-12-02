//! Replay the rust-anything recorded corpus (`cases.jsonl`, 200 cases
//! generated against the JS original) through the typed API.
//!
//! String args replay directly as UTF-8 bytes (`Buffer.from(s, "utf8")`).
//! Array args replay through a `Buffer.from(array)` coercion harness
//! (ToUint8: ToNumber → truncate → mod 256; NaN/±Infinity → 0), covering
//! the plain-JSON subset. Single-key `$buffer`/`$bytes` marker objects
//! decode to byte arrays the same way. Everything else either throws in
//! JS (recorded as `error`, skipped — no `ok`) or is a wire artifact.

use encoding_rs::qoder_encode_body;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// Single-key object whose only key is `key` — wire-marker encoding.
fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

/// JS `Array#toString`/`join(",")` for the ToNumber coercion subset.
fn js_join(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Array(a) => a
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                other => js_join(other),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// JS ToNumber for `Buffer.from(array)` element coercion.
fn js_to_number(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::Null => 0.0,
        Value::Array(_) => {
            let t = js_join(v).trim().to_string();
            if t.is_empty() {
                0.0
            } else {
                t.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        Value::Object(_) => f64::NAN,
    }
}

/// `Buffer.from(array)` ToUint8 coercion: ToNumber → trunc → mod 256;
/// NaN/±Infinity → 0.
fn bytes_of(items: &[Value]) -> Vec<u8> {
    items
        .iter()
        .map(|item| {
            let n = js_to_number(item);
            if n.is_finite() {
                n.trunc().rem_euclid(256.0) as u8
            } else {
                0
            }
        })
        .collect()
}

/// Decode the recorded `plaintext` argument into bytes, mirroring the
/// JS `Buffer.isBuffer / string / Buffer.from` dispatch for plain JSON.
/// `None` = JS throws or the value is not byte-representable.
fn decode_bytes(v: &Value) -> Option<Vec<u8>> {
    match v {
        Value::String(s) => Some(s.as_bytes().to_vec()),
        Value::Array(items) => Some(bytes_of(items)),
        Value::Object(_) => {
            let items = marker(v, "$buffer").or_else(|| marker(v, "$bytes"))?;
            items.as_array().map(|a| bytes_of(a))
        }
        _ => None,
    }
}

#[test]
fn recorded_cases_match() {
    let mut total = 0usize;
    let mut ran = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        if line.trim().is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("cases.jsonl is valid JSON");
        let f = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let (Some(plaintext), Some(expected)) = (args.first(), case.get("ok")) else {
            skipped += 1;
            continue;
        };
        if f != "qoderEncodeBody" {
            skipped += 1;
            mismatches.push(format!("unknown fn {f:?}"));
            continue;
        }
        let Some(expected) = expected.as_str() else {
            skipped += 1;
            continue;
        };
        let Some(bytes) = decode_bytes(plaintext) else {
            skipped += 1;
            continue;
        };

        ran += 1;
        let actual = qoder_encode_body(&bytes);
        if actual != expected {
            mismatches.push(format!(
                "args={args:?}: expected {expected:?}, got {actual:?}"
            ));
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 190, "only {ran} recorded cases replayed");
}
