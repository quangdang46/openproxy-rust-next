//! Replay the rust-anything recorded corpus (`cases.jsonl`, 124 cases
//! generated against the JS original) through the typed API.
//!
//! The typed API covers all four exports: `t` (→ `Value`),
//! `get_navigation` (→ `Vec<NavSection>`, serialized for comparison),
//! `is_valid_lang` (→ `bool`), `get_language` (→ `Language`,
//! serialized). All recorded args are plain JSON — no wire markers —
//! so every case replays. A missing argument maps to `null` (JS
//! `undefined` is unrepresentable; both miss every lookup identically
//! for these functions).

use serde_json::Value;
use gitbook_constants::{get_language, get_navigation, is_valid_lang, t};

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
        let Some(fn_name) = case.get("fn").and_then(Value::as_str) else {
            skipped += 1;
            continue;
        };
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let arg = |i: usize| args.get(i).cloned().unwrap_or(Value::Null);
        let Some(expected) = case.get("ok") else {
            skipped += 1; // recorded JS throw (none expected for these fns)
            continue;
        };
        replayed += 1;
        let got: Value = match fn_name {
            "t" => t(&arg(0), &arg(1)),
            "getNavigation" => serde_json::to_value(get_navigation(&arg(0)))
                .expect("nav serializes"),
            "isValidLang" => Value::Bool(is_valid_lang(&arg(0))),
            "getLanguage" => serde_json::to_value(get_language(&arg(0)))
                .expect("language serializes"),
            _ => {
                skipped += 1;
                replayed -= 1;
                continue;
            }
        };
        if &got != expected {
            mismatches.push(format!(
                "{case}\n  got {}\n  want {expected}",
                serde_json::to_string(&got).unwrap_or_default()
            ));
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    assert!(replayed >= 120, "only {replayed} cases replayed");
}
