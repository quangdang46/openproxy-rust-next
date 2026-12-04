//! Replay the rust-anything recorded corpus (`cases.jsonl`, 88 cases
//! generated against the JS original) through the typed API.
//!
//! The typed API takes `pathname: &str` + `body: &Value`. Recorded args
//! are `(pathname, body)` pairs. Only cases where `pathname` is a plain
//! JSON string are representable — every recorded `ok` is `null` anyway
//! (the fuzz corpus never contains the endpoint needles), and non-string
//! `pathname`s make the JS original throw (`error` recordings, skipped).
//! `body` is passed through verbatim; wire markers inside it only matter
//! if `body.input` is an array, which a marker object cannot be — so no
//! marker filtering is needed for correctness (a marker `body` just
//! yields `None`, matching `body?.input` on a non-plain object).

use serde_json::Value;
use translator_formats::detect_format_by_endpoint;

const CASES: &str = include_str!("../cases.jsonl");

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case is JSON");
        let Some(args) = case.get("args").and_then(Value::as_array) else {
            skipped += 1;
            continue;
        };
        let Some(expected) = case.get("ok") else {
            // Recorded JS throw — unrepresentable in the typed API.
            skipped += 1;
            continue;
        };
        let Some(pathname) = args.first().and_then(Value::as_str) else {
            // Non-string pathname: JS throws (no `ok`) or is unrepresentable.
            skipped += 1;
            continue;
        };
        let body = args.get(1).cloned().unwrap_or(Value::Null);
        replayed += 1;
        let actual = detect_format_by_endpoint(pathname, &body);
        // `ok` is `null` or a format string.
        let want = expected.as_str();
        let got = actual.map(|f| f.as_str());
        if got != want {
            mismatches.push(format!("{case} → got {got:?}, want {want:?}"));
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    // The fuzz corpus is mostly non-string pathnames (JS throws → no
    // `ok`); ~10 cases carry a string pathname.
    assert!(replayed >= 8, "only {replayed} cases replayed");
}
