//! Replay the rust-anything recorded corpus (`cases.jsonl`) through the
//! typed API.
//!
//! `sentinelHash` takes the raw JS value: strings hash their UTF-16
//! units (replayed through the typed [`sentinel_hash`]); non-string
//! args exercise JS property-read semantics (`null` → TypeError,
//! arrays → `charCodeAt` TypeError, plain objects without a `length`
//! property → empty hash) which the typed `&str` API cannot express —
//! those replay through [`port::sentinel_hash`], the verified engine
//! in the default build.

use chatgpt_web_sentinel::{port, sentinel_hash};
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
        if fname != "sentinelHash" {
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

        if let Value::String(s) = &arg {
            // Plain string -> the typed API.
            let got = sentinel_hash(s);
            let want = case.get("ok").and_then(Value::as_str).unwrap_or("");
            if got != want {
                mismatches.push(format!(
                    "sentinelHash({s:?}): expected {want:?}, got {got:?}"
                ));
            }
        } else {
            // Non-string JS value -> port preserves the JS semantics
            // (TypeErrors, empty-hash objects).
            match port::sentinel_hash(arg.clone()) {
                Ok(v) => {
                    let want = case.get("ok").and_then(Value::as_str).unwrap_or("");
                    let got = v.as_str().unwrap_or("");
                    if got != want {
                        mismatches.push(format!(
                            "sentinelHash({arg:?}): expected ok {want:?}, got {got:?}"
                        ));
                    }
                }
                Err(e) => {
                    let want = case.get("error").and_then(Value::as_str).unwrap_or("");
                    if !e.contains(want) {
                        mismatches.push(format!(
                            "sentinelHash({arg:?}): expected error {want:?}, got {e:?}"
                        ));
                    }
                }
            }
        }
    }

    eprintln!("recorded: total={total} ran={ran} skipped={skipped}");
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    assert!(ran >= 10, "only {ran}/{total} recorded cases replayed");
}
