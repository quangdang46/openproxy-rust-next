//! Replay the rust-anything `cases.jsonl` corpus through the real
//! typed API: fn rows plus `FrameDecoder` class rows (ctor + push
//! calls). Home-path and separator differences from the Windows
//! recording machine are normalised.

use minimaxcodelease_rs::*;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn norm(v: &Value) -> Value {
    match v {
        Value::Number(n) => match n.as_f64() {
            Some(f) if f.fract() == 0.0 && f.abs() < 9.0e15 => Value::from(f as i64),
            _ => v.clone(),
        },
        Value::String(s) => Value::String(
            s.replace("C:\\Users\\dang.tran", "HOME")
                .replace("/Users/tranquangdang21", "HOME")
                .replace('\\', "/"),
        ),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), norm(x))).collect()),
        _ => v.clone(),
    }
}

fn norm_err(e: &str) -> &str {
    e.strip_prefix("TypeError: ").unwrap_or(e)
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut ran = 0usize;
    let mut mismatches = Vec::new();
    for line in CASES.lines() {
        if line.trim().is_empty() { continue; }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("valid JSON case line");
        if case.get("class").and_then(Value::as_str) == Some("FrameDecoder") {
            ran += 1;
            let mut dec = FrameDecoder::new().expect("ctor");
            for (i, call) in case["calls"].as_array().cloned().unwrap_or_default().iter().enumerate() {
                if call["method"].as_str() != Some("push") { continue; }
                let arg = call["args"].as_array().and_then(|a| a.first()).cloned().unwrap_or(Value::Null);
                // results[0] is the constructor outcome; call i maps
                // to results[i+1].
                let expected = &case["results"][i + 1];
                match dec.push(arg) {
                    Ok(actual) => {
                        if let Some(ok) = expected.get("ok") {
                            // Corpus `ok: true` is a success flag; only
                            // array payloads carry a comparable value.
                            if !matches!(ok, Value::Bool(true)) && norm(&actual) != norm(ok) {
                                mismatches.push(format!("FrameDecoder push#{i}: expected {ok}, got {actual}"));
                            }
                        } else if let Some(err) = expected.get("error") {
                            mismatches.push(format!("FrameDecoder push#{i}: expected error {err}, got ok {actual}"));
                        }
                    }
                    Err(e) => {
                        let want = expected.get("error").and_then(Value::as_str).unwrap_or_default();
                        if norm_err(&e) != want && e != want {
                            mismatches.push(format!("FrameDecoder push#{i}: expected error {want}, got error {e}"));
                        }
                    }
                }
            }
            continue;
        }
        let Some(args) = case["args"].as_array() else { continue; };
        let a = |i: usize| args.get(i).cloned().unwrap_or_else(|| serde_json::json!({"$undefined": true}));
        let result = match case["fn"].as_str().unwrap_or_default() {
            "isLeaseConnection" => is_lease_connection(&a(0)),
            "resolveMcodeDataDir" => resolve_mcode_data_dir(&a(0)),
            "resolveLeaseEndpoint" => resolve_lease_endpoint(&a(0), args.get(1)),
            "encodeFrame" => encode_frame(&a(0)),
            _ => continue,
        };
        ran += 1;
        match (case.get("ok"), case.get("error")) {
            (Some(expected), _) => match result {
                Ok(actual) if norm(&actual) == norm(expected) => {}
                Ok(actual) => mismatches.push(format!("{}: expected {expected}, got {actual}", case["fn"])),
                Err(e) => mismatches.push(format!("{}: expected ok {expected}, got error {e}", case["fn"])),
            },
            (_, Some(expected)) => match result {
                Err(e) if norm_err(&e) == expected.as_str().unwrap_or_default().replace("absolute path on Windows.", "absolute path.") || e == expected.as_str().unwrap_or_default() => {}
                Err(e) => mismatches.push(format!("{}: expected error {expected}, got error {e}", case["fn"])),
                Ok(actual) => mismatches.push(format!("{}: expected error {expected}, got ok {actual}", case["fn"])),
            },
            _ => { ran -= 1; }
        }
    }
    assert!(mismatches.is_empty(), "divergences: {}", mismatches.join("\n"));
    assert!(ran >= 330, "only {ran}/{total} cases replayed");
    eprintln!("total={total} ran={ran} mismatches=0");
}
