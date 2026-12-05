//! Replay the rust-anything recorded corpus (`cases.jsonl`, 112 cases
//! generated against the JS original) through the typed API.
//!
//! Provider args are plain JSON (two args); unwrap error cases compare
//! [`executors_zed::UnwrapError::message`] to the recorded `error` string;
//! status cases compare the JS-shaped `to_value()` result. No wire-marker
//! cases exist in this corpus.

use executors_zed::{UnwrapError, normalize_status, normalize_zed_provider, unwrap_zed_line};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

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
        let args = case["args"].as_array().expect("args array");
        let (actual, expected): (Value, Value) = match case["fn"].as_str().unwrap() {
            "normalizeZedProvider" => {
                assert_eq!(args.len(), 2);
                (
                    normalize_zed_provider(Some(&args[0]), Some(&args[1])).to_value(),
                    case["ok"].clone(),
                )
            }
            "unwrapZedLine" => {
                assert_eq!(args.len(), 1);
                match (unwrap_zed_line(Some(&args[0])), &case["ok"]) {
                    (Err(e), Value::Null) if case.get("error").is_some() => (
                        Value::String(e.message().to_string()),
                        case["error"].clone(),
                    ),
                    (Ok(line), _) => (
                        line.map(|l| l.to_value()).unwrap_or(Value::Null),
                        case["ok"].clone(),
                    ),
                    (Err(_), _) => (Value::Null, case["ok"].clone()),
                }
            }
            "normalizeStatus" => {
                assert_eq!(args.len(), 1);
                (normalize_status(&args[0]).to_value(), case["ok"].clone())
            }
            other => panic!("unknown recorded export: {other}"),
        };
        if actual != expected {
            mismatches += 1;
            eprintln!("MISMATCH {}: expected={expected} got={actual}", case["fn"]);
        }
        replayed += 1;
    }

    eprintln!("total={total} replayed={replayed} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert_eq!(replayed, 112, "all recorded cases must replay");
    assert_eq!(total, 112, "corpus size changed");
}

#[test]
fn unwrap_error_messages_match_v8() {
    assert_eq!(
        UnwrapError::Null.message(),
        "Cannot read properties of null (reading 'replace')"
    );
    assert_eq!(
        UnwrapError::Undefined.message(),
        "Cannot read properties of undefined (reading 'replace')"
    );
    assert_eq!(
        UnwrapError::NotAString.message(),
        "line.replace is not a function"
    );
}
