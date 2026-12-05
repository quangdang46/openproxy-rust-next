//! Replay the rust-anything recorded corpus (`cases.jsonl`, 556 cases
//! generated against the JS original) through the typed API.
//!
//! - `extractJsonPath(root, paths)` — both args replay as `&Value`
//!   (all marker forms understood); `ok` compares as `Value`.
//! - `buildAuthorizeUrl(pk, redirectUri, keyName)` — `&str` args
//!   replay when JSON strings; `keyName` replays as `Option<&str>`
//!   (string → `Some`, absent/`$undefined` → `None`, other → skipped).
//!   `MIMO_PLATFORM_URL` is read from env — recorded with the default
//!   (unset) → `https://platform.xiaomimimo.com`.
//! - `decryptCallback(privateKeyDer, encryptedB64)` — der replays as
//!   `&Value` (all 216 recorded cases are errors; `$buffer`/`$bytes`
//!   markers understood), `encryptedB64` as `&str`; `error` records
//!   assert `Err` with the exact message.

use oauth_providers::{build_authorize_url, decrypt_callback, extract_json_path};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn is_undef(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined"))
}

/// `keyName` arg → `Option<Option<&str>>`: outer None = unrepresentable.
fn opt_str<'a>(v: Option<&'a Value>) -> Option<Option<&'a str>> {
    match v {
        None => Some(None),
        Some(Value::String(s)) => Some(Some(s.as_str())),
        Some(o) if is_undef(o) => Some(None),
        _ => None,
    }
}

#[test]
fn recorded_cases_replay() {
    unsafe { std::env::remove_var("MIMO_PLATFORM_URL") };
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
            "extractJsonPath" => {
                replayed += 1;
                match (
                    extract_json_path(
                        args.first().unwrap_or(&Value::Null),
                        args.get(1).unwrap_or(&Value::Null),
                    ),
                    case.get("ok"),
                    case.get("error"),
                ) {
                    (Ok(g), Some(expected), _) => {
                        if &g != expected {
                            mismatches.push(format!(
                                "{case}\n  got {g}, want {expected}"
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
                    (Ok(g), _, _) => {
                        mismatches.push(format!("{case}\n  got Ok({g}), want error"))
                    }
                    (Err(e), _, _) => {
                        mismatches.push(format!("{case}\n  got Err({e}), want ok"))
                    }
                }
            }
            "buildAuthorizeUrl" => {
                let (Some(pk), Some(ru)) = (
                    args.first().and_then(Value::as_str),
                    args.get(1).and_then(Value::as_str),
                ) else {
                    skipped += 1;
                    continue;
                };
                let Some(kn) = opt_str(args.get(2)) else {
                    skipped += 1;
                    continue;
                };
                replayed += 1;
                let got = Value::String(build_authorize_url(pk, ru, kn));
                match case.get("ok") {
                    Some(expected) if &got != expected => {
                        mismatches.push(format!("{case}\n  got {got}, want {expected}"));
                    }
                    None => mismatches.push(format!("{case}\n  got {got}, want error")),
                    _ => {}
                }
            }
            "decryptCallback" => {
                let Some(Value::String(b64)) = args.get(1) else {
                    skipped += 1;
                    continue;
                };
                replayed += 1;
                match (
                    decrypt_callback(args.first().unwrap_or(&Value::Null), b64),
                    case.get("ok"),
                    case.get("error"),
                ) {
                    (Ok(g), Some(expected), _) => {
                        if &g != expected {
                            mismatches.push(format!(
                                "{case}\n  got {g}, want {expected}"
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
                    (Ok(g), _, _) => {
                        mismatches.push(format!("{case}\n  got Ok({g}), want error"))
                    }
                    (Err(e), _, _) => {
                        mismatches.push(format!("{case}\n  got Err({e}), want ok"))
                    }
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
    assert!(replayed >= 500, "only {replayed} cases replayed");
}
