//! Replay the rust-anything recorded corpus (`cases.jsonl`) through the
//! typed API.
//!
//! `cookieHeader` takes the raw JS storage-state value and applies
//! truthiness/`typeof` filtering that the typed `(name, value)` pair
//! API cannot express — every recorded arg is a non-storage-state JSON
//! value, so all cases replay through
//! [`cookie_header_from_value`]/`port::cookie_header`, the verified
//! engine in the default build.

use chatgpt_web_imagegen_http::cookie_header_from_value;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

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
        if fname != "cookieHeader" {
            skipped += 1;
            continue;
        }
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let arg = args.first().cloned().unwrap_or(Value::Null);
        ran += 1;
        match cookie_header_from_value(&arg) {
            Ok(got) => {
                let want = case.get("ok").and_then(Value::as_str).unwrap_or("");
                if got != want {
                    mismatches.push(format!(
                        "cookieHeader({arg:?}): expected {want:?}, got {got:?}"
                    ));
                }
            }
            Err(e) => {
                let want = case.get("error").and_then(Value::as_str).unwrap_or("");
                mismatches.push(format!(
                    "cookieHeader({arg:?}): unexpected error {e:?} (want ok {want:?})"
                ));
            }
        }
    }

    eprintln!("recorded: total={total} ran={ran} skipped={skipped}");
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    assert!(ran >= 10, "only {ran}/{total} recorded cases replayed");
}
