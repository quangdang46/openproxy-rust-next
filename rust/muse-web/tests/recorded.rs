//! Replay the rust-anything recorded corpus (`cases.jsonl`, 281 cases
//! generated against the JS original) through the typed API.
//!
//! All seven exports take `&Value` args — every recorded JSON arg
//! (including `$utf16`/`$num`/`$undefined` markers, which the typed
//! helpers understand) replays verbatim.
//! - Script builders compare the `String` result to `ok`.
//! - `parseCookiePairs`/`toMuseCookies` compare the `Value` result.
//! - `cookieHeaderOf` compares `String` to `ok`, normalizing a
//!   `{"$utf16":[…]}` `ok` marker via `from_utf16_lossy` (the typed API
//!   returns `String`).
//! - `missingSessionCookies` compares `Vec<String>` wrapped as a JSON
//!   array.
//! - `error` records assert `Err` with the exact message (the typed
//!   API returns V8 `.message` text without the `TypeError:` prefix).

use muse_web::{
    attach_file_script, cookie_header_of, fetch_as_base64_script, fill_input_script,
    missing_session_cookies, parse_cookie_pairs, to_muse_cookies,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// `ok` may be a `{"$utf16":[u16…]}` marker for a JS string — decode
/// lossily for comparison with a `String` result.
fn ok_as_lossy_string(v: &Value) -> Option<String> {
    if let Value::String(s) = v {
        return Some(s.clone());
    }
    let units: Vec<u16> = v
        .as_object()?
        .get("$utf16")?
        .as_array()?
        .iter()
        .filter_map(|u| u.as_u64().and_then(|u| u16::try_from(u).ok()))
        .collect();
    Some(String::from_utf16_lossy(&units))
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
        let a1 = args.get(1);
        let a2 = args.get(2);

        match fn_name {
            "fillInputScript" => {
                replayed += 1;
                let got = fill_input_script(a0);
                match (got, case.get("ok"), case.get("error")) {
                    (Ok(s), Some(expected), _) => {
                        let want = ok_as_lossy_string(expected);
                        if want.as_deref() != Some(s.as_str()) {
                            mismatches.push(format!(
                                "{case}\n  got {s:?}, want {expected}"
                            ));
                        }
                    }
                    (Err(e), _, Some(Value::String(ee))) => {
                        if &e != ee {
                            mismatches.push(format!("{case}\n  got Err({e}), want Err({ee})"));
                        }
                    }
                    (Ok(s), _, _) => {
                        mismatches.push(format!("{case}\n  got Ok({s:?}), want error"))
                    }
                    (Err(e), _, _) => {
                        mismatches.push(format!("{case}\n  got Err({e}), want ok"))
                    }
                }
            }
            "attachFileScript" => {
                replayed += 1;
                let got = attach_file_script(a0, a1.unwrap_or(&Value::Null), a2.unwrap_or(&Value::Null));
                match (got, case.get("ok"), case.get("error")) {
                    (Ok(s), Some(expected), _) => {
                        let want = ok_as_lossy_string(expected);
                        if want.as_deref() != Some(s.as_str()) {
                            mismatches.push(format!(
                                "{case}\n  got {s:?}, want {expected}"
                            ));
                        }
                    }
                    (Err(e), _, Some(Value::String(ee))) => {
                        if &e != ee {
                            mismatches.push(format!("{case}\n  got Err({e}), want Err({ee})"));
                        }
                    }
                    (Ok(s), _, _) => {
                        mismatches.push(format!("{case}\n  got Ok({s:?}), want error"))
                    }
                    (Err(e), _, _) => {
                        mismatches.push(format!("{case}\n  got Err({e}), want ok"))
                    }
                }
            }
            "fetchAsBase64Script" => {
                replayed += 1;
                let got = fetch_as_base64_script(a0);
                match (got, case.get("ok"), case.get("error")) {
                    (Ok(s), Some(expected), _) => {
                        let want = ok_as_lossy_string(expected);
                        if want.as_deref() != Some(s.as_str()) {
                            mismatches.push(format!(
                                "{case}\n  got {s:?}, want {expected}"
                            ));
                        }
                    }
                    (Err(e), _, Some(Value::String(ee))) => {
                        if &e != ee {
                            mismatches.push(format!("{case}\n  got Err({e}), want Err({ee})"));
                        }
                    }
                    (Ok(s), _, _) => {
                        mismatches.push(format!("{case}\n  got Ok({s:?}), want error"))
                    }
                    (Err(e), _, _) => {
                        mismatches.push(format!("{case}\n  got Err({e}), want ok"))
                    }
                }
            }
            "parseCookiePairs" | "toMuseCookies" => {
                let got = if fn_name == "parseCookiePairs" {
                    parse_cookie_pairs(a0)
                } else {
                    to_muse_cookies(a0)
                };
                replayed += 1;
                match (got, case.get("ok"), case.get("error")) {
                    (Ok(g), Some(expected), _) => {
                        if &g != expected {
                            mismatches.push(format!(
                                "{case}\n  got {g}, want {expected}"
                            ));
                        }
                    }
                    (Err(e), _, Some(Value::String(ee))) => {
                        if &e != ee {
                            mismatches.push(format!("{case}\n  got Err({e}), want Err({ee})"));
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
            "cookieHeaderOf" => {
                replayed += 1;
                let got = cookie_header_of(a0);
                match (got, case.get("ok"), case.get("error")) {
                    (Ok(s), Some(expected), _) => {
                        let want = ok_as_lossy_string(expected);
                        if want.as_deref() != Some(s.as_str()) {
                            mismatches.push(format!(
                                "{case}\n  got {s:?}, want {expected}"
                            ));
                        }
                    }
                    (Err(e), _, Some(Value::String(ee))) => {
                        if &e != ee {
                            mismatches.push(format!("{case}\n  got Err({e}), want Err({ee})"));
                        }
                    }
                    (Ok(s), _, _) => {
                        mismatches.push(format!("{case}\n  got Ok({s:?}), want error"))
                    }
                    (Err(e), _, _) => {
                        mismatches.push(format!("{case}\n  got Err({e}), want ok"))
                    }
                }
            }
            "missingSessionCookies" => {
                replayed += 1;
                let got = missing_session_cookies(a0);
                let got_v = got.map(|v| serde_json::json!(v));
                match (got_v, case.get("ok"), case.get("error")) {
                    (Ok(g), Some(expected), _) => {
                        if &g != expected {
                            mismatches.push(format!(
                                "{case}\n  got {g}, want {expected}"
                            ));
                        }
                    }
                    (Err(e), _, Some(Value::String(ee))) => {
                        if &e != ee {
                            mismatches.push(format!("{case}\n  got Err({e}), want Err({ee})"));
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
    assert!(replayed >= 250, "only {replayed} cases replayed");
}
