//! Replay the rust-anything recorded corpus (`cases.jsonl`, 135 cases
//! generated against the JS original in `open-sse/shared/qoder/queue.js`)
//! through the typed API.
//!
//! Cases that exercise JS-only values the typed domain cannot express —
//! wire-marker objects (`$undefined`, `$num`, `$utf16`, `$bytes`,
//! `$map`, `$set`, `$date`, `$bigint`, `$aliasproto`) — or the
//! unrepresentable `{fromStatus: null}` destructuring TypeError are
//! skipped and counted, not failed. Everything representable must
//! match the recorded output exactly.

use qoder_queue_rs::{
    compute_qoder_queue_delay_ms, is_qoder_queued_body, parse_qoder_queue_info,
    parse_qoder_queue_status,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// True when `v` contains a rust-anything wire-marker object
/// (single-key object whose key starts with `$`).
fn has_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            (o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
                || o.values().any(has_marker)
        }
        Value::Array(a) => a.iter().any(has_marker),
        _ => false,
    }
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn get<'a>(obj: &'a Value, key: &str) -> Option<&'a Value> {
    match obj {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

/// `toNumber(v)` — mirrors the port: finite number or `^-?\d+(\.\d+)?$`
/// numeric string.
fn to_number(v: Option<&Value>) -> Option<f64> {
    let v = v?;
    match v {
        Value::Number(n) => {
            let f = n.as_f64()?;
            f.is_finite().then_some(f)
        }
        Value::String(s) => {
            let t = s.trim();
            // Strict port regex: ^-?\d+(\.\d+)?$
            let body = t.strip_prefix('-').unwrap_or(t);
            let mut parts = body.split('.');
            let int_ok = parts
                .next()
                .is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
            let frac_ok = match parts.next() {
                None => true,
                Some(f) => !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()),
            };
            if parts.next().is_none() && int_ok && frac_ok {
                t.parse::<f64>().ok()
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Extract the two delay hints from a recorded `info` argument exactly
/// as the JS `info?.retryAfterSeconds ?? info?.waitTime` + toNumber
/// chain does.
fn hints(arg: &Value) -> (Option<f64>, Option<f64>) {
    (
        to_number(get(arg, "retryAfterSeconds")),
        to_number(get(arg, "waitTime")),
    )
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
        let fname = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let arg0 = args.first().cloned().unwrap_or(Value::Null);
        let arg1 = args.get(1).cloned();

        if args.iter().any(has_marker) {
            skipped += 1;
            continue;
        }

        let actual: Result<Value, String> = match fname {
            "parseQoderQueueInfo" => Ok(parse_qoder_queue_info(&arg0)
                .map(|i| i.to_value())
                .unwrap_or(Value::Null)),
            "isQoderQueuedBody" => Ok(Value::Bool(is_qoder_queued_body(&arg0))),
            "parseQoderQueueStatus" => Ok(parse_qoder_queue_status(&arg0)
                .map(|s| s.to_value())
                .unwrap_or(Value::Null)),
            "computeQoderQueueDelayMs" => {
                // `{ fromStatus = false } = {}` — undefined → {},
                // null → TypeError (unrepresentable → skip), other
                // primitives → fromStatus falsy; objects read the flag.
                let from_status = match arg1.as_ref() {
                    None => false,
                    Some(Value::Null) => {
                        skipped += 1;
                        continue;
                    }
                    Some(Value::Object(o)) => o
                        .get("fromStatus")
                        .is_some_and(|v| js_truthy(v)),
                    Some(_) => false,
                };
                let (ra, wt) = hints(&arg0);
                let ms = compute_qoder_queue_delay_ms(ra, wt, from_status);
                Ok(if ms.fract() == 0.0 {
                    Value::from(ms as i64)
                } else {
                    serde_json::Number::from_f64(ms).map_or(Value::Null, Value::Number)
                })
            }
            _ => {
                skipped += 1;
                continue;
            }
        };

        match (actual, case.get("error"), case.get("ok")) {
            (Err(e), Some(expected), _) => {
                let emsg = e.strip_prefix("TypeError: ").unwrap_or(&e);
                if expected.as_str() == Some(emsg) {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "{fname} args={args:?}: error mismatch: expected {expected}, got {e}"
                    ));
                }
            }
            (Err(e), None, _) => mismatches.push(format!(
                "{fname} args={args:?}: unexpected error {e} (recorded ok={:?})",
                case.get("ok")
            )),
            (Ok(actual), Some(_), _) => mismatches.push(format!(
                "{fname} args={args:?}: recorded error but got ok {actual}"
            )),
            (Ok(actual), None, Some(ok)) => {
                if has_marker(ok) {
                    skipped += 1;
                } else if actual == *ok {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "{fname} args={args:?}: expected {}, got {actual}",
                        serde_json::to_string(ok).unwrap()
                    ));
                }
            }
            (Ok(_), None, None) => skipped += 1,
        }
    }

    eprintln!(
        "recorded cases: {total} total, {ran} replayed, {skipped} skipped (JS-only values)"
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 50, "only {ran} recorded cases replayed");
}
