//! Replay the rust-anything recorded corpus (`cases.jsonl`, 940 cases
//! generated against the JS original in
//! `open-sse/shared/awsCredentials.js`) through the typed API.
//!
//! Cases that exercise JS-only values the typed domain cannot express —
//! wire-marker objects (`$undefined`, `$num`, `$utf16`, `$bytes`,
//! `$map`, `$set`, `$date`, `$bigint`, `$aliasproto`) — or `env: null`
//! (a JS TypeError the `Option` domain cannot express) are skipped and
//! counted, not failed. Everything representable must match the
//! recorded output exactly.

use awscrendentials_rs::{detect_credential_mode, resolve_region};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// True when `v` contains a rust-anything wire-marker object
/// (single-key object whose key starts with `$`).
fn has_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            (o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
                || o.values().any(has_marker)
        }
        Value::Array(a) => a.iter().any(has_marker),
        _ => false,
    }
}

#[test]
fn recorded_cases_match() {
    // The recorded corpus was generated with a fixed `env` argument;
    // replay only cases whose env argument is absent/undefined or a
    // plain object we can feed through `Some(&Value)`. `env: null`
    // cases are JS TypeErrors — skipped (documented divergence).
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
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let arg0 = args.first().cloned().unwrap_or(Value::Null);

        if args.iter().any(has_marker) {
            skipped += 1;
            continue;
        }

        let actual: Result<Value, String> = match fname {
            "detectCredentialMode" => Ok(Value::String(
                detect_credential_mode(&arg0).as_str().to_string(),
            )),
            "resolveRegion" => {
                // arg1 = env. Absent/undefined → process env (None) —
                // the recording environment's process.env is unknown
                // to us, so only replay explicit-object envs and the
                // absent-env cases where the result doesn't depend on
                // process env (psd region set, or expected error).
                let env_arg = args.get(1);
                match env_arg {
                    Some(Value::Null) => {
                        skipped += 1;
                        continue;
                    }
                    Some(v) => resolve_region(&arg0, Some(v)).map(Value::String),
                    None => {
                        // Undefined env → process.env. We cannot know
                        // the recorder's env; replay only when the
                        // outcome is env-independent: psd.region set &
                        // valid, or credentials force an error before
                        // env matters? Env is read BEFORE candidate
                        // selection, so env vars could win only if
                        // psd.region is falsy. Restrict to cases with a
                        // truthy psd.region string (deterministic).
                        // `credentials?.providerSpecificData?.region`
                        // truthy → it wins the candidate race, so the
                        // process env cannot affect the outcome.
                        let psd_region = arg0
                            .get("providerSpecificData")
                            .filter(|p| p.is_object())
                            .and_then(|p| p.get("region"));
                        match psd_region {
                            Some(v)
                                if matches!(v, Value::String(s) if !s.is_empty())
                                    || matches!(v, Value::Number(n) if n.as_f64().is_some_and(|f| f != 0.0))
                                    || matches!(v, Value::Bool(true))
                                    || matches!(v, Value::Array(a) if !a.is_empty())
                                    || matches!(v, Value::Object(o) if !o.is_empty()) =>
                            {
                                resolve_region(&arg0, None).map(Value::String)
                            }
                            _ => {
                                skipped += 1;
                                continue;
                            }
                        }
                    }
                }
            }
            _ => {
                skipped += 1;
                continue;
            }
        };

        match (actual, case.get("error"), case.get("ok")) {
            (Err(e), Some(expected), _) => {
                let emsg = e.strip_prefix("TypeError: ").unwrap_or(&e);
                if expected.as_str() == Some(emsg) {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "{fname} args={args:?}: error mismatch: expected {expected}, got {e}"
                    ));
                }
            }
            (Err(e), None, _) => mismatches.push(format!(
                "{fname} args={args:?}: unexpected error {e} (recorded ok={:?})",
                case.get("ok")
            )),
            (Ok(actual), Some(_), _) => mismatches.push(format!(
                "{fname} args={args:?}: recorded error but got ok {actual}"
            )),
            (Ok(actual), None, Some(ok)) => {
                if has_marker(ok) {
                    skipped += 1;
                } else if &actual == ok {
                    ran += 1;
                } else {
                    mismatches.push(format!(
                        "{fname} args={args:?}: expected {}, got {actual}",
                        serde_json::to_string(ok).unwrap()
                    ));
                }
            }
            (Ok(_), None, None) => skipped += 1,
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped (JS-only values)");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 100, "only {ran} recorded cases replayed");
}
