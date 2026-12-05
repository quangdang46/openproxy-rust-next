//! Replay the rust-anything recorded corpus (`cases.jsonl`, 431 cases)
//! through the real typed API.
//!
//! `signature_from_json` / `transform_request_from_json` decode the
//! corpus's plain-JSON arguments (including `$undefined` and `$num`
//! markers) the same way the JS original coerced them. Cases carrying
//! wire-only values that cannot be represented as plain JSON (`$utf16`
//! surrogate markers, `$bigint`, `$date`, `$map`, `$set`, `$bytes`,
//! `$buffer`) are skipped and counted.

use executors_iflow::{create_iflow_signature, signature_from_json, transform_request_from_json};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        let args = case["args"].as_array().expect("args array");
        assert_eq!(args.len(), 4);

        match case["fn"].as_str().expect("fn name") {
            "createIFlowSignature" => {
                let expected = match signature_from_json(args) {
                    // A wire marker collapsed during coercion (or a
                    // truthy non-string key that could not be decoded).
                    Ok(None) => {
                        skipped += 1;
                        continue;
                    }
                    other => other,
                };
                replayed += 1;
                let mismatch = match (&expected, case.get("error")) {
                    (Ok(Some(signature)), None) => {
                        signature.as_str() != case["ok"].as_str().unwrap_or_default()
                    }
                    (Err(msg), Some(error)) => msg != error.as_str().unwrap_or_default(),
                    // `Ok(None)` means an unrepresentable wire marker;
                    // no such case is expected among plain-JSON args.
                    (Ok(None), _) | (Ok(Some(_)), Some(_)) | (Err(_), None) => true,
                };
                if mismatch {
                    mismatches += 1;
                    eprintln!("MISMATCH {line} got {expected:?}");
                }
            }
            "transformRequest" => {
                let Some(actual) = transform_request_from_json(args) else {
                    skipped += 1;
                    continue;
                };
                replayed += 1;
                let ok = match actual {
                    Ok(v) => Some(v),
                    Err(msg) => {
                        assert_eq!(
                            case.get("error").and_then(Value::as_str),
                            Some(msg.as_str())
                        );
                        None
                    }
                };
                if case
                    .get("ok")
                    .is_some_and(|expected| ok.as_ref() != Some(expected))
                {
                    mismatches += 1;
                    eprintln!("MISMATCH {line} got {ok:?}");
                }
            }
            other => panic!("unexpected recorded function {other}"),
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert_eq!(replayed, total, "every recorded case should replay");
}

#[test]
fn typed_signature_matches_coerced_json_path() {
    let args = serde_json::json!(["agent", "session-1", 1234, "secret"]);
    let from_json = signature_from_json(args.as_array().unwrap())
        .unwrap()
        .unwrap();
    let typed = create_iflow_signature(&executors_iflow::SignatureInput::new(
        "agent",
        "session-1",
        "1234",
        "secret",
    ));
    assert_eq!(from_json, typed);
}
