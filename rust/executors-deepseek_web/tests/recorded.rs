//! Replay the rust-anything recorded corpus (`cases.jsonl`, 202 cases
//! generated against the JS original) through the typed API.
//!
//! - `extractUserToken(credentials)` — `&Value` arg replays verbatim;
//!   `ok: null` maps to `None`, string `ok` to `Some`.
//! - `messagesToPrompt(messages, historyWindow)` — `messages` replays
//!   as `&Value`; `historyWindow` replays as `Option<f64>` (JSON number
//!   → `Some`, `{"$num":…}` → parsed f64 incl. NaN/±Infinity/-0,
//!   `{"$undefined":true}`/absent → `None`). `error` records assert
//!   `Err` with the exact message; `ok` is the prompt string.

use executors_deepseek_web::{extract_user_token, messages_to_prompt};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn is_undef(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined"))
}

/// `{"$num": "…"}` marker → f64.
fn num_marker(v: &Value) -> Option<f64> {
    let s = v.as_object()?.get("$num")?.as_str()?;
    Some(match s {
        "NaN" => f64::NAN,
        "Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        "-0" => -0.0,
        _ => s.parse().unwrap_or(f64::NAN),
    })
}

/// historyWindow arg → `Option<f64>`; `None` outer = unrepresentable.
fn opt_f64(v: Option<&Value>) -> Option<Option<f64>> {
    match v {
        None => Some(None),
        Some(Value::Number(n)) => match n.as_f64() {
            Some(f) => Some(Some(f)),
            None => None,
        },
        Some(o) if is_undef(o) => Some(None),
        Some(other) => num_marker(other).map(|f| Some(f)),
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

        match fn_name {
            "extractUserToken" => {
                replayed += 1;
                let got = extract_user_token(args.first().unwrap_or(&Value::Null));
                match case.get("ok") {
                    Some(Value::Null) => {
                        if got.is_some() {
                            mismatches.push(format!("{case}\n  got {got:?}, want null"));
                        }
                    }
                    Some(Value::String(s)) => {
                        if got.as_deref() != Some(s.as_str()) {
                            mismatches.push(format!("{case}\n  got {got:?}, want {s}"));
                        }
                    }
                    other => mismatches.push(format!(
                        "{case}\n  got {got:?}, want {other:?}"
                    )),
                }
            }
            "messagesToPrompt" => {
                let Some(hw) = opt_f64(args.get(1)) else {
                    skipped += 1;
                    continue;
                };
                replayed += 1;
                let got = messages_to_prompt(
                    args.first().unwrap_or(&Value::Null),
                    hw,
                );
                match (got, case.get("ok"), case.get("error")) {
                    (Ok(s), Some(Value::String(expected)), _) => {
                        if &s != expected {
                            mismatches.push(format!(
                                "{case}\n  got {s:?}, want {expected:?}"
                            ));
                        }
                    }
                    (Err(e), _, Some(Value::String(expected_err))) => {
                        if &e != expected_err {
                            mismatches.push(format!(
                                "{case}\n  got Err({e}), want Err({expected_err})"
                            ));
                        }
                    }
                    (Ok(s), _, _) => {
                        mismatches.push(format!(
                            "{case}\n  got Ok({s:?}), want error/other"
                        ))
                    }
                    (Err(e), Some(expected), _) => mismatches.push(format!(
                        "{case}\n  got Err({e}), want {expected}"
                    )),
                    (Err(e), None, None) => {
                        mismatches.push(format!("{case}\n  got Err({e}), want error record"))
                    }
                    (got_res, ok, err) => mismatches.push(format!(
                        "{case}\n  got {got_res:?}, ok={ok:?}, error={err:?}"
                    )),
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
