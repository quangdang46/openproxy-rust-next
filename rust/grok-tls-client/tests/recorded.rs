//! Replay the rust-anything `cases.jsonl` corpus through the real
//! typed API.

use grok_tls_client::*;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut ran = 0usize;
    let mut mismatches = Vec::new();
    for line in CASES.lines() {
        if line.trim().is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("valid JSON case line");
        let args = case["args"].as_array().expect("args array");
        let a0 = args.first().cloned().unwrap_or(Value::Null);
        let result = match case["fn"].as_str().unwrap_or_default() {
            "isCloudflareChallenge" => is_cloudflare_challenge(&a0),
            _ => continue,
        };
        ran += 1;
        match (case.get("ok"), case.get("error")) {
            (Some(expected), _) => match result {
                Ok(actual) if actual == *expected => {}
                Ok(actual) => mismatches.push(format!(
                    "{}: expected {expected}, got {actual}",
                    case["fn"]
                )),
                Err(e) => mismatches.push(format!(
                    "{}: expected ok {expected}, got error {e}",
                    case["fn"]
                )),
            },
            (_, Some(expected)) => match result {
                Err(e) if e == expected.as_str().unwrap_or_default() => {}
                Err(e) => mismatches.push(format!(
                    "{}: expected error {expected}, got error {e}",
                    case["fn"]
                )),
                Ok(actual) => mismatches.push(format!(
                    "{}: expected error {expected}, got ok {actual}",
                    case["fn"]
                )),
            },
            _ => {
                ran -= 1;
            }
        }
    }

    assert!(mismatches.is_empty(), "divergences: {}", mismatches.join("\n"));
    assert!(ran >= 22, "only {ran}/{total} cases replayed");
    eprintln!("total={total} ran={ran} mismatches=0");
}
