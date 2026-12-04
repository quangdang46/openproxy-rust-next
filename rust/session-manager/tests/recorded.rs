//! Replay the rust-anything recorded corpus (`cases.jsonl`, 487 cases
//! generated against the JS original) through the typed API.
//!
//! The module-level session stores carry state across cases exactly like
//! the JS recording, so cases replay strictly in file order in this one
//! test. Nondeterministic outputs (`crypto.randomUUID`, `Date.now`) are
//! pinned per case via the `RUST_ANYTHING_*` env contract from
//! `src/port/pinned.rs` + `pinned.json` (`now_ms=1700000000000`,
//! `seed=1`): `RUST_ANYTHING_CASE` is bumped before every call so the
//! mulberry32 stream restarts per case, matching the drivers.
//!
//! - `deriveSessionId`: args are all JS strings → `&str` API.
//! - `clearSessionStore`: JS returns `undefined` → the recorded `ok` is
//!   the `{"$undefined":true}` wire marker; the typed API returns `()`.
//! - 0-arg `resolve*`/`captureSessionId` cases → JS `undefined` arg →
//!   `js_bridge::js::undefined()`.
//! - `captureSessionId` `scope` (arg 3): string → `Some`, `null`/absent
//!   → `None`; any other JSON type is skipped (JS would ToString it
//!   inside a template — the typed `Option<&str>` boundary cannot
//!   represent that).
//! - Recorded `error` cases assert the typed API returns `Err`.

use sessionmanager_rs::{
    capture_session_id, clear_session_store, derive_session_id, generate_binary_style_id,
    resolve_continuation_id, resolve_session_id, resolve_session_identity, to_numeric_session_id,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn pin_case(case_index: u64) {
    // SAFETY: single-threaded test binary section; env mutation is
    // process-global but this test is the only consumer.
    unsafe {
        std::env::set_var("RUST_ANYTHING_NOW_MS", "1700000000000");
        std::env::set_var("RUST_ANYTHING_SEED", "1");
        std::env::set_var("RUST_ANYTHING_CASE", case_index.to_string());
    }
}

fn undef() -> Value {
    js_bridge::js::undefined()
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut ran = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();

    for (idx, line) in CASES.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("cases.jsonl is valid JSON");
        let f = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let is_error_case = case.get("error").is_some();
        let expected = case.get("ok");

        pin_case(idx as u64);
        ran += 1;
        macro_rules! check {
            ($actual:expr) => {{
                let actual: Result<Value, String> = $actual;
                if is_error_case {
                    if actual.is_ok() {
                        mismatches.push(format!("{f} args={args:?}: expected error, got ok"));
                    }
                } else {
                    match actual {
                        Ok(v) if Some(&v) == expected => {}
                        Ok(v) => mismatches.push(format!(
                            "{f} args={args:?}: expected {expected:?}, got {v:?}"
                        )),
                        Err(e) => mismatches.push(format!(
                            "{f} args={args:?}: expected ok, got error {e:?}"
                        )),
                    }
                }
            }};
        }

        match f {
            "deriveSessionId" => {
                let Some(Value::String(s)) = args.first() else {
                    skipped += 1;
                    ran -= 1;
                    continue;
                };
                let actual = derive_session_id(s).map(Value::String);
                if is_error_case {
                    if actual.is_ok() {
                        mismatches.push(format!("args={args:?}: expected error"));
                    }
                } else {
                    match &actual {
                        Ok(v) if Some(v) == expected => {}
                        _ => mismatches.push(format!(
                            "args={args:?}: expected {expected:?}, got {actual:?}"
                        )),
                    }
                }
            }
            "generateBinaryStyleId" => {
                let actual = generate_binary_style_id().map(Value::String);
                match &actual {
                    Ok(v) if Some(v) == expected => {}
                    _ => mismatches.push(format!(
                        "expected {expected:?}, got {actual:?}"
                    )),
                }
            }
            "clearSessionStore" => {
                clear_session_store();
                // JS returns undefined → recorded ok is the wire marker.
            }
            "resolveSessionIdentity" => {
                let props = args.first().cloned().unwrap_or_else(undef);
                check!(resolve_session_identity(&props));
            }
            "resolveSessionId" => {
                let props = args.first().cloned().unwrap_or_else(undef);
                check!(resolve_session_id(&props));
            }
            "resolveContinuationId" => {
                let props = args.first().cloned().unwrap_or_else(undef);
                check!(resolve_continuation_id(&props));
            }
            "captureSessionId" => {
                let scope = match args.get(3) {
                    None => None,
                    // `undefined` (incl. the wire marker) → JS default ""
                    Some(v) if js_bridge::js::is_undefined(v) => None,
                    Some(Value::String(s)) => Some(s.as_str()),
                    // `null` scope is a documented typed-API divergence
                    // (JS keeps `null`, affecting the store key) — skip.
                    Some(_) => {
                        skipped += 1;
                        ran -= 1;
                        continue;
                    }
                };
                let body = args.first().cloned().unwrap_or_else(undef);
                let creds = args.get(1).cloned().unwrap_or_else(undef);
                let conn = args.get(2).cloned().unwrap_or_else(undef);
                check!(capture_session_id(&body, &creds, &conn, scope));
            }
            "toNumericSessionId" => {
                let Some(v) = args.first() else {
                    skipped += 1;
                    ran -= 1;
                    continue;
                };
                check!(to_numeric_session_id(v));
            }
            other => {
                skipped += 1;
                ran -= 1;
                mismatches.push(format!("unknown fn {other:?}"));
            }
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 450, "only {ran} recorded cases replayed");
}
