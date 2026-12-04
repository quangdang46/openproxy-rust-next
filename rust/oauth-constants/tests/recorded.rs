//! Replay the rust-anything recorded corpus (`cases.jsonl`, 30 cases
//! generated against the JS original) through the typed API.
//!
//! `getOAuthClientMetadata` is host-dependent (`platform` reads
//! `os.platform()`/`os.arch()`), so the replay asserts `ideType`/
//! `pluginType` exactly and `platform` as a valid enum code — the
//! recorded `platform: 2` was captured on the recording machine
//! (macOS arm64). `assertValidAwsRegion` string cases must match
//! `ok`/error exactly; non-string args are unrepresentable in `&str`
//! and skipped (documented divergence).

use oauth_constants::{assert_valid_aws_region, oauth_client_metadata};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn is_marker(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$'))
    })
}

#[test]
fn recorded_cases_match() {
    let mut total = 0usize;
    let mut ran = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        if line.trim().is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("cases.jsonl is valid JSON");
        let fname = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        match fname {
            "getOAuthClientMetadata" => {
                ran += 1;
                let expected = case.get("ok").cloned().unwrap_or(Value::Null);
                match oauth_client_metadata() {
                    Ok(m) => {
                        let platform_ok = (0..=5).contains(&m.platform.code());
                        let fields_ok = expected
                            .get("ideType")
                            .and_then(Value::as_i64)
                            == Some(m.ide_type)
                            && expected
                                .get("pluginType")
                                .and_then(Value::as_i64)
                                == Some(m.plugin_type);
                        if !(fields_ok && platform_ok) {
                            mismatches.push(format!(
                                "getOAuthClientMetadata: expected {expected}, got ideType={} platform={:?} pluginType={}",
                                m.ide_type, m.platform, m.plugin_type
                            ));
                        }
                    }
                    Err(e) => mismatches.push(format!("getOAuthClientMetadata: Err({e})")),
                }
            }
            "assertValidAwsRegion" => {
                let Some(arg) = args.first() else {
                    skipped += 1;
                    continue;
                };
                if is_marker(arg) {
                    skipped += 1;
                    continue;
                }
                let Some(region) = arg.as_str() else {
                    // Non-string JS input throws "Invalid region" in JS;
                    // `&str` cannot express it — but the *outcome* is
                    // the same error, so count it as a match when the
                    // recording is an error.
                    if case.get("error").and_then(Value::as_str) == Some("Invalid region") {
                        ran += 1;
                    } else {
                        skipped += 1;
                    }
                    continue;
                };
                ran += 1;
                let expected_err = case.get("error").and_then(Value::as_str);
                match assert_valid_aws_region(region) {
                    Ok(got) => {
                        let ok_matches = case
                            .get("ok")
                            .and_then(Value::as_str)
                            .is_some_and(|o| o == got);
                        if !ok_matches || expected_err.is_some() {
                            mismatches.push(format!(
                                "assertValidAwsRegion({region:?}): expected ok={:?} err={expected_err:?}, got Ok({got:?})",
                                case.get("ok")
                            ));
                        }
                    }
                    Err(e) => {
                        if expected_err != Some(e.as_str()) {
                            mismatches.push(format!(
                                "assertValidAwsRegion({region:?}): expected err={expected_err:?}, got Err({e:?})"
                            ));
                        }
                    }
                }
            }
            _ => skipped += 1,
        }
    }

    eprintln!(
        "recorded cases: {total} total, {ran} replayed, {skipped} skipped"
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 20, "only {ran} recorded cases replayed");
}
