//! Replay the rust-anything recorded corpus (`cases.jsonl`, 123 cases
//! generated against the JS original) through the typed API.
//!
//! - `crc32`: only plain JSON arrays whose elements are all numbers are
//!   representable (each element's JS `ToInt32` low byte is the CRC
//!   input). Strings/`$bytes`/objects and non-numeric elements exercise
//!   JS iterable/`ToInt32` coercions → skipped.
//! - `encodeEventFrame`: plain JSON args (plus `{"$undefined":true}`,
//!   which the typed API honors as JS `undefined`) replay exactly,
//!   including the `null`-headers TypeError. Any other wire marker
//!   (`$num`, `$utf16`, `$bytes`, `$map`, `$set`, `$bigint`, `$date`,
//!   `$utf16obj`) is unrepresentable → skipped.

use awseventstream_rs::{crc32, encode_event_frame};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// True when `v` (or a nested value) is a single-key wire-marker object
/// other than `$undefined` (which the typed API models as JS
/// `undefined`).
fn has_foreign_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            let foreign = o
                .keys()
                .any(|k| k.starts_with('$') && k != "$undefined");
            foreign || o.values().any(has_foreign_marker)
        }
        Value::Array(a) => a.iter().any(has_foreign_marker),
        _ => false,
    }
}

/// JS `ToInt32` for a JSON number (trunc toward zero, mod 2^32).
fn to_int32(n: f64) -> i32 {
    if !n.is_finite() || n == 0.0 {
        return 0;
    }
    let t = n.trunc();
    let m = t.rem_euclid(4294967296.0);
    if m >= 2147483648.0 {
        (m - 4294967296.0) as i32
    } else {
        m as i32
    }
}

/// Decode a crc32 argument: a plain array of JSON numbers → the byte
/// stream JS would feed the CRC (each element's `ToInt32` low byte).
fn decode_crc32_arg(v: &Value) -> Option<Vec<u8>> {
    let arr = v.as_array()?;
    arr.iter()
        .map(|n| {
            let f = n.as_f64()?;
            Some(to_int32(f) as u8)
        })
        .collect()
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
        if args.iter().any(has_foreign_marker) {
            skipped += 1;
            continue;
        }

        match f {
            "crc32" => {
                let Some(bytes) = args.first().and_then(decode_crc32_arg) else {
                    skipped += 1;
                    continue;
                };
                match case.get("ok").and_then(Value::as_u64) {
                    Some(expected) if case.get("error").is_none() => {
                        ran += 1;
                        let actual = crc32(&bytes) as u64;
                        if actual != expected {
                            mismatches.push(format!(
                                "crc32 {bytes:?}: expected {expected}, got {actual}"
                            ));
                        }
                    }
                    _ => skipped += 1,
                }
            }
            "encodeEventFrame" => {
                // headers: absent arg → None (JS default {}); present →
                // Some(&Value) — null reproduces the TypeError.
                let headers = args.first();
                let payload = args.get(1);
                let expected_bytes = case
                    .get("ok")
                    .and_then(|ok| ok.get("$bytes"))
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .filter_map(|n| n.as_u64().and_then(|u| u8::try_from(u).ok()))
                            .collect::<Vec<u8>>()
                    });
                match (expected_bytes, case.get("error")) {
                    (Some(expected), None) => {
                        ran += 1;
                        match encode_event_frame(headers, payload) {
                            Ok(actual) if actual == expected => {}
                            Ok(actual) => mismatches.push(format!(
                                "encodeEventFrame {args:?}: expected {} bytes, got {}",
                                expected.len(),
                                actual.len()
                            )),
                            Err(e) => mismatches.push(format!(
                                "encodeEventFrame {args:?}: unexpected error {e}"
                            )),
                        }
                    }
                    (None, Some(err)) => {
                        ran += 1;
                        match encode_event_frame(headers, payload) {
                            Err(e) if e.to_string() == err.as_str().unwrap_or("") => {}
                            other => mismatches.push(format!(
                                "encodeEventFrame {args:?}: expected error {err}, got {other:?}"
                            )),
                        }
                    }
                    _ => skipped += 1,
                }
            }
            _ => skipped += 1,
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    // Guard against the harness silently decaying to zero coverage.
    assert!(ran >= 90, "only {ran} recorded cases replayed");
}
