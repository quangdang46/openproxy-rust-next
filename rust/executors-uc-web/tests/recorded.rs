//! Replay the rust-anything recorded corpus (`cases.jsonl`) through the
//! typed API. Both recorded cases are zero-argument catalog listings; the
//! typed result is converted back with `to_value()` and compared to the
//! recorded `ok` array verbatim.

use executors_uc_web::{list_uc_image_models, list_uc_video_models, UcImageModel, UcVideoModel};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

#[test]
fn recorded_cases_match() {
    let mut total = 0usize;
    let mut ran = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        if line.trim().is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("cases.jsonl is valid JSON");
        let fname = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let expected = case.get("ok").cloned().unwrap_or(Value::Null);

        let actual = match fname {
            "listUcImageModels" => Value::Array(
                list_uc_image_models()
                    .iter()
                    .map(UcImageModel::to_value)
                    .collect(),
            ),
            "listUcVideoModels" => Value::Array(
                list_uc_video_models()
                    .iter()
                    .map(UcVideoModel::to_value)
                    .collect(),
            ),
            _ => continue,
        };
        ran += 1;
        if actual != expected {
            mismatches.push(format!("{fname}: catalog mismatch"));
        }
    }

    eprintln!("recorded: total={total} ran={ran}");
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    assert_eq!(ran, total, "all recorded cases should replay");
}
