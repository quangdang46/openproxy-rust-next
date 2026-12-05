//! Replay the rust-anything recorded corpus (`cases.jsonl`, 33 cases
//! generated against the JS original) through the typed API.
//!
//! This crate's `port::` engine IS the JS-semantics layer: it
//! interprets the recorder's single-key wire markers
//! (`{"$undefined":…}`, `{"$num":…}`, `{"$bigint":…}`, `{"$utf16":…}`,
//! `{"$map":…}`, `{"$set":…}`, `{"$date":…}`, `{"$bytes":…}`,
//! `{"$buffer":…}`) exactly the way the JS decoder revives them, so
//! every recorded case replays verbatim — including the marker-arg
//! cases that a thin typed port would have to skip.

use request_details_headers::sanitize_headers;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

#[test]
fn recorded_cases_match() {
    let mut total = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        if line.trim().is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("cases.jsonl is valid JSON");
        assert_eq!(case["fn"].as_str(), Some("sanitizeHeaders"));
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        // `sanitizeHeaders(headers)` — a missing arg is JS `undefined`,
        // which the recorder encodes as the {"$undefined":true} marker;
        // every recorded call carries exactly one arg.
        let arg = args.first().cloned().unwrap_or(json_undefined());

        match sanitize_headers(arg) {
            Ok(actual) => {
                if Some(&actual) != case.get("ok") {
                    mismatches.push(format!(
                        "args={args:?}: expected {:?}, got {actual}",
                        case.get("ok")
                    ));
                }
            }
            Err(e) => mismatches.push(format!("args={args:?}: unexpected Err({e})")),
        }
    }

    eprintln!("recorded cases: {total} total");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(total >= 30, "only {total} recorded cases replayed");
}

fn json_undefined() -> Value {
    serde_json::json!({"$undefined": true})
}
