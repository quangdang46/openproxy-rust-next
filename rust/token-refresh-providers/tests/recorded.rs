//! Replay the rust-anything recorded corpus (`cases.jsonl`, 223 cases
//! generated against the JS original) through the typed API.
//!
//! - `classifyOAuthRefreshError(errorText, status)`: `errorText` replays
//!   when it is a JSON string or absent/`undefined`-marker (`None`);
//!   `status` replays when it is a JSON number or absent/`undefined`
//!   (`None`). Non-string errorText (JS `JSON.parse` stringifies) and
//!   `{"$num":…}`/`{"$undefined":…}` status markers are skipped.
//! - `refreshZedToken()` takes no args and always returns `null`.

use serde_json::Value;
use token_refresh_providers::{classify_o_auth_refresh_error, refresh_zed_token};

const CASES: &str = include_str!("../cases.jsonl");

fn is_undef(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined"))
}

/// `undefined` marker / absent → `None`; JSON string → `Some(&str)`;
/// anything else → unrepresentable (`None` outer).
fn opt_str_arg(v: Option<&Value>) -> Option<Option<String>> {
    match v {
        None => Some(None),
        Some(Value::String(s)) => Some(Some(s.clone())),
        Some(o) if is_undef(o) => Some(None),
        _ => None,
    }
}

fn opt_f64_arg(v: Option<&Value>) -> Option<Option<f64>> {
    match v {
        None => Some(None),
        Some(Value::Number(n)) => match n.as_f64() {
            Some(f) => Some(Some(f)),
            None => None,
        },
        Some(o) if is_undef(o) => Some(None),
        _ => None,
    }
}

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
        let Some(expected) = case.get("ok") else {
            skipped += 1;
            continue;
        };

        match fn_name {
            "classifyOAuthRefreshError" => {
                let Some(error_text) = opt_str_arg(args.first()) else {
                    skipped += 1;
                    continue;
                };
                let Some(status) = opt_f64_arg(args.get(1)) else {
                    skipped += 1;
                    continue;
                };
                replayed += 1;
                let got = classify_o_auth_refresh_error(
                    error_text.as_deref(),
                    status,
                );
                if &got != expected {
                    mismatches.push(format!("{case}\n  got {got}, want {expected}"));
                }
            }
            "refreshZedToken" => {
                replayed += 1;
                let got = refresh_zed_token();
                if &got != expected {
                    mismatches.push(format!("{case}\n  got {got}, want {expected}"));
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
    assert!(replayed >= 150, "only {replayed} cases replayed");
}
