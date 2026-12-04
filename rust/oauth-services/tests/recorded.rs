//! Replay the rust-anything recorded corpus (`cases.jsonl`, 188 cases
//! generated against the JS original) through the typed API.
//!
//! - `buildKimchiAuthUrl(callback, state)` and
//!   `validateOAuthEndpoint(rawUrl, field)` take `&Value` — every
//!   recorded JSON arg replays verbatim (no wire markers in this
//!   corpus).
//! - `decodeIdTokenEmail(idToken)` takes `&str` — only string args
//!   replay; non-string args are skipped (JS returns `undefined`,
//!   which the typed signature makes unrepresentable).
//! - `validateOAuthEndpoint` error cases carry an `error` field —
//!   asserted as `Err` with the exact recorded message.
//! - `ok: {"$undefined":true}` (decodeIdTokenEmail misses) maps to
//!   `None`.

use oauth_services::{build_kimchi_auth_url, decode_id_token_email, validate_o_auth_endpoint};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn is_undef(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined"))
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
            "buildKimchiAuthUrl" => {
                replayed += 1;
                let got = Value::String(build_kimchi_auth_url(
                    args.first().unwrap_or(&Value::Null),
                    args.get(1).unwrap_or(&Value::Null),
                ));
                match case.get("ok") {
                    Some(expected) if &got != expected => {
                        mismatches.push(format!("{case}\n  got {got}, want {expected}"));
                    }
                    None => mismatches.push(format!("{case}\n  got {got}, want error")),
                    _ => {}
                }
            }
            "validateOAuthEndpoint" => {
                replayed += 1;
                let got = validate_o_auth_endpoint(
                    args.first().unwrap_or(&Value::Null),
                    args.get(1).unwrap_or(&Value::Null),
                );
                match (got, case.get("ok"), case.get("error")) {
                    (Ok(s), Some(expected), _) => {
                        let got = Value::String(s);
                        if &got != expected {
                            mismatches.push(format!(
                                "{case}\n  got {got}, want {expected}"
                            ));
                        }
                    }
                    (Err(e), _, Some(expected_err)) => {
                        if e != expected_err.as_str().unwrap_or("") {
                            mismatches.push(format!(
                                "{case}\n  got Err({e}), want Err({expected_err})"
                            ));
                        }
                    }
                    (Ok(s), _, _) => {
                        mismatches.push(format!("{case}\n  got Ok({s}), want error"))
                    }
                    (Err(e), Some(expected), _) => mismatches.push(format!(
                        "{case}\n  got Err({e}), want {expected}"
                    )),
                    (Err(e), None, None) => {
                        mismatches.push(format!("{case}\n  got Err({e}), want error record"))
                    }
                }
            }
            "decodeIdTokenEmail" => {
                let Some(Value::String(tok)) = args.first() else {
                    skipped += 1;
                    continue;
                };
                replayed += 1;
                let got = decode_id_token_email(tok);
                let got_v = got.map(Value::from).unwrap_or_else(|| {
                    serde_json::json!({"$undefined": true})
                });
                match case.get("ok") {
                    Some(expected) if &got_v != expected => {
                        mismatches.push(format!("{case}\n  got {got_v}, want {expected}"));
                    }
                    None => mismatches.push(format!("{case}\n  got {got_v}, want error")),
                    _ => {}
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
    assert!(replayed >= 80, "only {replayed} cases replayed");
    let _ = is_undef;
}
