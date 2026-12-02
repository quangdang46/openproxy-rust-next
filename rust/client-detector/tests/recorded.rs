//! Replay the rust-anything recorded corpus (`cases.jsonl`, 344 cases
//! generated against the JS original) through the typed API.
//!
//! `{$undefined: true}` args map to `None` (JS `undefined` → default
//! params / falsy short-circuits); absent args also map to `None`.
//! Every other wire marker is unrepresentable and the case is skipped —
//! the corpus contains only `$undefined`.

use clientdetector_rs::{detect_client_tool, is_native_passthrough};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

/// True when `v` (or a nested value) is a single-key wire-marker object.
fn has_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            o.keys().any(|k| k.starts_with('$')) || o.values().any(has_marker)
        }
        Value::Array(a) => a.iter().any(has_marker),
        _ => false,
    }
}

/// Decode an arg slot: absent or `$undefined` → `None`; other markers →
/// `Err(())` (unrepresentable); plain value → `Some`.
fn slot(args: &[Value], i: usize) -> Result<Option<&Value>, ()> {
    match args.get(i) {
        None => Ok(None),
        Some(v) if marker(v, "$undefined").is_some() => Ok(None),
        Some(v) if has_marker(v) => Err(()),
        Some(v) => Ok(Some(v)),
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
        let Some(expected) = case.get("ok").or_else(|| case.get("error")) else {
            skipped += 1;
            continue;
        };
        let is_err_case = case.get("error").is_some();

        // Represent the typed result uniformly: Ok(value-as-JSON) or Err(message).
        let actual: Result<Value, String> = match f {
            "detectClientTool" => {
                let (Ok(h), Ok(b)) = (slot(&args, 0), slot(&args, 1)) else {
                    skipped += 1;
                    continue;
                };
                detect_client_tool(h, b).map(|t| match t {
                    Some(tool) => Value::String(tool.as_str().to_string()),
                    None => Value::Null,
                })
            }
            "isNativePassthrough" => {
                let (Ok(t), Ok(p)) = (slot(&args, 0), slot(&args, 1)) else {
                    skipped += 1;
                    continue;
                };
                is_native_passthrough(t, p).map(Value::Bool)
            }
            _ => {
                skipped += 1;
                mismatches.push(format!("unknown fn {f:?}"));
                continue;
            }
        };

        let matched = if is_err_case {
            // Recorded `error` is the bare V8 message (index.cjs strips
            // the "TypeError: " prefix); the typed API returns it bare.
            actual
                .as_ref()
                .err()
                .is_some_and(|e| Value::String(e.clone()) == *expected)
        } else {
            actual.as_ref().ok() == Some(expected)
        };
        if matched {
            ran += 1;
        } else {
            mismatches.push(format!(
                "{f} args={:?}: expected {}, got {:?}",
                args, expected, actual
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
    assert!(ran >= 335, "only {ran} recorded cases replayed");
}
