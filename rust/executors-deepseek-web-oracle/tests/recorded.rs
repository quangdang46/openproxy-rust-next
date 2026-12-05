//! Replay plain-JSON rows of the 101-case `cases.jsonl` corpus through the
//! real typed API. Wire-marker / arbitrary-JS coercion cases are skipped
//! and counted (they stay available via the `napi-compat` scaffold).
//!
//! Usage: record cases are `{"fn", "args", "ok"|"error"}`.

use executors_deepseek_web_oracle::{parse_deep_seek_error_payload, resolve_model_options};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        if line.trim().is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("valid JSON case line");
        let args = case["args"].as_array().expect("args array");
        let Some(model) = args.first().and_then(Value::as_str) else {
            skipped += 1;
            continue;
        };
        let Some(body) = args.get(1) else {
            skipped += 1;
            continue;
        };
        if let Some(expected) = case.get("ok") {
            let actual = match case["fn"].as_str().unwrap_or_default() {
                "resolveModelOptions" => resolve_model_options(model, body).to_value(),
                "parseDeepSeekErrorPayload" => {
                    match parse_deep_seek_error_payload(body) {
                        Some(e) => e.to_value(),
                        None => Value::Null,
                    }
                }
                _ => {
                    skipped += 1;
                    continue;
                }
            };
            replayed += 1;
            if &actual != expected {
                mismatches.push(format!("{}: expected {expected}, got {actual}", case["fn"]));
            }
        } else {
            // JS-error cases are preserved in the compat scaffold; typed API
            // has no non-string `model` argument to throw on.
            skipped += 1;
        }
    }

    assert!(mismatches.is_empty(), "divergences: {}", mismatches.join("\n"));
    assert!(replayed >= 14, "only {replayed}/{total} cases replayed");
    eprintln!("total={total} replayed={replayed} skipped={skipped} mismatches=0");
}
