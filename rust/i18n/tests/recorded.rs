//! Replay the rust-anything recorded corpus (`cases.jsonl`, 96 cases
//! generated against the JS original) through the typed API.
//!
//! Both exports take a locale value; the typed API takes `&str`. Only
//! recorded string args are representable — every non-string arg
//! (objects, arrays, numbers, null, markers) yields `"en"`/`false` in JS
//! but cannot be expressed as `&str`; those cases are skipped. All
//! recorded `ok` values for string args replay exactly.

use i18n::{is_supported_locale, normalize_locale};
use serde_json::Value;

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
        let Some(arg) = args.first().and_then(Value::as_str) else {
            skipped += 1;
            continue;
        };
        let Some(expected) = case.get("ok") else {
            skipped += 1;
            continue;
        };
        replayed += 1;
        match case["fn"].as_str() {
            Some("normalizeLocale") => {
                let got = normalize_locale(arg);
                if got != expected.as_str().unwrap_or("") {
                    mismatches.push(format!("{case} → got {got:?}"));
                }
            }
            Some("isSupportedLocale") => {
                let got = is_supported_locale(arg);
                if got != expected.as_bool().unwrap_or(false) {
                    mismatches.push(format!("{case} → got {got}"));
                }
            }
            _ => skipped += 1,
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    assert!(replayed >= 60, "only {replayed} cases replayed");
}
