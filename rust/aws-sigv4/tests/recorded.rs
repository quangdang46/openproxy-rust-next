//! Replay the rust-anything recorded corpus (`cases.jsonl`, 61 cases
//! generated against the JS original) through the typed API.
//!
//! - `escapeUri(value)` — one arg, any JSON value; ok is a string.
//! - `signAwsRequest(props)` — one arg; ok is the headers object.
//! - Corpus error strings are V8 messages without the class prefix;
//!   the port emits `"TypeError: …"` / `"Error: …"` / `"URIError: …"`
//!   — the prefix is stripped before comparing. Node crypto errors
//!   (`The "data" argument…`) carry no prefix and compare verbatim.

use awssigv4_rs::{escape_uri, sign_aws_request};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn strip_class_prefix(e: &str) -> &str {
    for p in ["TypeError: ", "Error: ", "URIError: ", "RangeError: "] {
        if let Some(rest) = e.strip_prefix(p) {
            return rest;
        }
    }
    e
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        let f = case["fn"].as_str().expect("fn");
        let args = case["args"].as_array().expect("args array");
        assert_eq!(args.len(), 1);

        replayed += 1;
        let result: Result<Value, String> = match f {
            "escapeUri" => escape_uri(&args[0]).map(Value::String),
            "signAwsRequest" => sign_aws_request(&args[0]),
            other => panic!("unknown fn {other}"),
        };

        match (case.get("error"), result) {
            (Some(expected), Err(e)) => {
                let got = strip_class_prefix(&e);
                let want = expected.as_str().unwrap_or("");
                if got != want {
                    mismatches += 1;
                    eprintln!(
                        "MISMATCH {f} arg={} error got={got:?} want={want:?}",
                        args[0]
                    );
                }
            }
            (None, Ok(out)) => {
                if out != case["ok"] {
                    mismatches += 1;
                    eprintln!(
                        "MISMATCH {f} arg={}\n  got  {}\n  want {}",
                        args[0], out, case["ok"]
                    );
                }
            }
            (Some(e), Ok(out)) => {
                mismatches += 1;
                eprintln!("MISMATCH {f} arg={} expected error {e}, got {out}", args[0]);
            }
            (None, Err(e)) => {
                mismatches += 1;
                eprintln!("MISMATCH {f} arg={} expected ok, got error {e}", args[0]);
            }
        }
    }

    eprintln!("total={total} replayed={replayed} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
}
