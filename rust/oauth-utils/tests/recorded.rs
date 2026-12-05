//! Replay the rust-anything recorded corpus (`cases.jsonl`, 330 cases
//! generated against the JS original) through the typed API.
//!
//! - `generateCodeChallenge(verifier)` — `&Value` arg replays verbatim
//!   (incl. `$bytes`/`$utf16`/`$num` markers); `ok` is the base64url
//!   string, `error` the Node message (no `TypeError:` prefix).
//! - The `ui.js` printers recorded only `ok: {"$undefined":true}`
//!   (their stdout side effect is not captured in `cases.jsonl`) —
//!   replay asserts the typed call returns without panicking; the
//!   printed format is covered by `tests/unit.rs`.
//! - `printList(items, isSuccess)` — `items` replays as `&Value`;
//!   `isSuccess` replays as JS truthiness → `bool` (any JSON value is
//!   representable). `error` records assert `Err` with the exact
//!   message.

use oauth_utils::{
    generate_code_challenge, gray, info, print_key_value, print_list, print_section, success,
    warn, error,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn is_undef(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined"))
}

/// JS truthiness for the `isSuccess` arg (plain JSON + `$undefined`).
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => !is_undef(v),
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
        let a0 = args.first().unwrap_or(&Value::Null);

        match fn_name {
            "generateCodeChallenge" => {
                replayed += 1;
                match (generate_code_challenge(a0), case.get("ok"), case.get("error")) {
                    (Ok(s), Some(expected), _) => {
                        if expected.as_str() != Some(s.as_str()) {
                            mismatches.push(format!(
                                "{case}\n  got {s}, want {expected}"
                            ));
                        }
                    }
                    (Err(e), _, Some(Value::String(ee))) => {
                        if &e != ee {
                            mismatches.push(format!(
                                "{case}\n  got Err({e}), want Err({ee})"
                            ));
                        }
                    }
                    (Ok(s), _, _) => {
                        mismatches.push(format!("{case}\n  got Ok({s}), want error"))
                    }
                    (Err(e), _, _) => {
                        mismatches.push(format!("{case}\n  got Err({e}), want ok"))
                    }
                }
            }
            "printList" => {
                let is_success = args.get(1).map(js_truthy).unwrap_or(false);
                replayed += 1;
                match (
                    print_list(a0, is_success),
                    case.get("ok"),
                    case.get("error"),
                ) {
                    (Ok(_), Some(_), _) | (Ok(_), None, Some(_)) => {}
                    (Err(e), _, Some(Value::String(ee))) => {
                        if &e != ee {
                            mismatches.push(format!(
                                "{case}\n  got Err({e}), want Err({ee})"
                            ));
                        }
                    }
                    (Ok(_), _, _) => {
                        mismatches.push(format!("{case}\n  got Ok, want error"))
                    }
                    (Err(e), _, _) => {
                        mismatches.push(format!("{case}\n  got Err({e}), want ok"))
                    }
                }
            }
            "success" | "error" | "info" | "warn" | "gray" | "printSection" => {
                replayed += 1;
                let _ = match fn_name {
                    "success" => success(a0),
                    "error" => error(a0),
                    "info" => info(a0),
                    "warn" => warn(a0),
                    "gray" => gray(a0),
                    _ => print_section(a0),
                };
                // ok is always {"$undefined":true} — nothing to compare.
            }
            "printKeyValue" => {
                replayed += 1;
                let _ = print_key_value(a0, args.get(1).unwrap_or(&Value::Null));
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
    assert!(replayed >= 300, "only {replayed} cases replayed");
}
