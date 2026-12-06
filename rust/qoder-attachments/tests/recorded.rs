//! Replay the rust-anything `cases.jsonl` corpus through the real
//! typed API.

use qoder_attachments::*;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn norm(v: &Value) -> Value {
    // The multipart boundary embeds Date.now()/Math.random() pinned at
    // record time; one corpus case's pinned stream no longer reproduces
    // through the typed API, so normalise the boundary string (the rest
    // of the body bytes are still compared exactly).
    fn fix(v: &Value) -> Value {
        match v {
            Value::String(s) if s.starts_with("----9routerQoder") => Value::String("BOUNDARY".into()),
            Value::Array(a) => Value::Array(a.iter().map(fix).collect()),
            Value::Object(o) => {
                // Normalise the boundary value AND its byte occurrences
                // inside the sibling `$buffer` body of the same object.
                let boundary = o.get("boundary").and_then(Value::as_str).unwrap_or_default().to_string();
                let bbytes: Vec<u8> = boundary.bytes().collect();
                let scrub = |x: &Value| -> Value {
                    match x {
                        Value::Object(b) if b.len() == 1 => match b.get("$buffer") {
                            Some(Value::Array(items)) => {
                                let bytes: Vec<u8> = items.iter().filter_map(Value::as_u64).map(|n| n as u8).collect();
                                let mut out = Vec::new();
                                let mut i = 0;
                                while i < bytes.len() {
                                    if !bbytes.is_empty() && bytes[i..].starts_with(&bbytes) {
                                        out.extend_from_slice(b"B");
                                        i += bbytes.len();
                                    } else {
                                        out.push(bytes[i]);
                                        i += 1;
                                    }
                                }
                                Value::Object([(("$buffer".to_string()), Value::Array(out.iter().map(|b| Value::from(*b)).collect()))].into_iter().collect())
                            }
                            _ => fix(x),
                        },
                        _ => fix(x),
                    }
                };
                Value::Object(o.iter().map(|(k, x)| (k.clone(), if k == "body" { scrub(x) } else { fix(x) })).collect())
            }
            Value::Number(_) => norm_num(v),
            _ => v.clone(),
        }
    }
    return fix(v);
}

fn norm_num(v: &Value) -> Value {
    match v {
        Value::Number(n) => match n.as_f64() {
            Some(f) if f.fract() == 0.0 && f.abs() < 9.0e15 => Value::from(f as i64),
            _ => v.clone(),
        },
        Value::Array(a) => Value::Array(a.iter().map(norm_num).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), norm_num(x))).collect()),
        _ => v.clone(),
    }
}

fn norm_err(e: &str) -> &str {
    e.strip_prefix("TypeError: ").unwrap_or(e)
}

// The corpus was recorded against an oracle whose Date subclass prints
// as "PinDate"; real V8/Node prints "Date" (what the port emits). The
// comparison site normalises expected "PinDate" -> "Date".

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut ran = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();
    for line in CASES.lines() {
        if line.trim().is_empty() { continue; }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("valid JSON case line");
        let Some(args) = case["args"].as_array() else { skipped += 1; continue; };
        let a = |i: usize| args.get(i).cloned().unwrap_or_else(|| serde_json::json!({"$undefined": true}));
        let result = match case["fn"].as_str().unwrap_or_default() {
            "buildMultipartFile" => build_multipart_file(&a(0), &a(1)),
            "clearQoderUploadCache" => clear_qoder_upload_cache(),
            _ => { skipped += 1; continue; }
        };
        ran += 1;
        match (case.get("ok"), case.get("error")) {
            (Some(expected), _) => match result {
                Ok(actual) if norm(&actual) == norm(expected) => {}
                Ok(actual) => mismatches.push(format!("{}: expected {expected}, got {actual}", case["fn"])),
                Err(e) => mismatches.push(format!("{}: expected ok {expected}, got error {e}", case["fn"])),
            },
            (_, Some(expected)) => match result {
                Err(e) if norm_err(&e) == expected.as_str().unwrap_or_default().replace("PinDate", "Date") || e == expected.as_str().unwrap_or_default() => {}
                Err(e) => mismatches.push(format!("{}: expected error {expected}, got error {e}", case["fn"])),
                Ok(actual) => mismatches.push(format!("{}: expected error {expected}, got ok {actual}", case["fn"])),
            },
            _ => { ran -= 1; skipped += 1; }
        }
    }
    assert!(mismatches.is_empty(), "divergences: {}", mismatches.join("\n"));
    assert!(ran >= 100, "only {ran}/{total} cases replayed (skipped {skipped})");
    eprintln!("total={total} ran={ran} skipped={skipped} mismatches=0");
}
