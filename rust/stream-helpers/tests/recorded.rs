//! Replay the rust-anything recorded corpus (`cases.jsonl`, 614 cases
//! generated against the JS original) through the typed API.
//!
//! Args are fed to `port::*` verbatim: the `js-bridge` helpers natively
//! understand the wire-marker objects (`$undefined`, `$num`, `$utf16`,
//! `$bytes`, ...) that `cases.jsonl` uses to encode non-plain-JSON JS
//! values, and `port` emits the same markers in its `Value` output.
//! Recorded `error` cases assert the typed API returns `Err`.
//! Numbers compare as `f64` (JS has only doubles).

use serde_json::Value;

use streamhelpers_rs::{
    build_stream_error_bytes, ensure_stream_tool_call_ids, fix_invalid_id, format_sse,
    has_valuable_content, parse_sse_line,
};

const CASES: &str = include_str!("../cases.jsonl");

fn is_undef_marker(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true))
    })
}

/// JS `undefined` wire marker for internal port calls.
fn js_undefined() -> Value {
    serde_json::json!({ "$undefined": true })
}

/// JS-value equality: numbers compare as `f64`.
fn js_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            x.as_f64() == y.as_f64()
                || (x.as_f64().is_some_and(|f| f.is_nan())
                    && y.as_f64().is_some_and(|f| f.is_nan()))
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| js_eq(p, q))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| js_eq(v, w)))
        }
        _ => a == b,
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
        let expected = case.get("ok");
        let is_error_case = case.get("error").is_some();

        let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Null);

        ran += 1;
        let actual: Result<Value, String> = match f {
            "parseSSELine" => {
                let fmt = match args.get(1) {
                    None => None,
                    Some(v) if is_undef_marker(v) => None,
                    Some(v) => Some(v.clone()),
                };
                parse_sse_line(arg(0), fmt)
            }
            "hasValuableContent" => has_valuable_content(arg(0), arg(1)),
            "ensureStreamToolCallIds" => ensure_stream_tool_call_ids(arg(0), arg(1)),
            "fixInvalidId" => fix_invalid_id(arg(0)),
            "formatSSE" => format_sse(arg(0), arg(1)),
            "buildStreamErrorBytes" => build_stream_error_bytes(arg(0), arg(1), arg(2)),
            other => { skipped += 1; ran -= 1; mismatches.push(format!("unknown fn {other:?}")); continue; }
        };

        if is_error_case {
            if actual.is_ok() {
                mismatches.push(format!(
                    "args={args:?}: expected error, got ok {:?}",
                    actual.unwrap()
                ));
            }
        } else {
            match actual {
                Ok(v) => {
                    if !expected.is_some_and(|e| js_eq(e, &v)) {
                        mismatches.push(format!(
                            "args={args:?}: expected {expected:?}, got {v:?}"
                        ));
                    }
                }
                Err(e) => mismatches.push(format!(
                    "args={args:?}: expected ok {expected:?}, got error {e:?}"
                )),
            }
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
}
