//! Replay the rust-anything recorded corpus (`cases.jsonl`, 26 cases
//! generated against the JS original) through the typed API.
//!
//! The corpus is SEQUENTIAL: `applyKiroSessionReplay` mutates the
//! process-global session store and later cases depend on earlier
//! ones (including the mid-file `clearKiroSessionReplayStore`). Cases
//! replay strictly in file order, matching the recording.
//!
//! - `applyKiroSessionReplay` takes one props arg; expected `ok` is
//!   the `{history, currentMessage, replayed}` object.
//! - `clearKiroSessionReplayStore` returns `undefined` in JS; the
//!   typed API returns `()` — we just verify it doesn't error.
//! - Error strings compare verbatim (the port already emits the JS
//!   message including any `TypeError:` prefix handling — corpus
//!   errors are V8 messages; see below).

use kirosessionreplay_rs::{apply_kiro_session_replay, clear_kiro_session_replay_store};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        let f = case["fn"].as_str().expect("fn");
        let args = case["args"].as_array().expect("args array");

        match f {
            "applyKiroSessionReplay" => {
                // JS `applyKiroSessionReplay()` with no arg → undefined →
                // destructures to the {} default.
                let arg = args
                    .first()
                    .cloned()
                    .unwrap_or_else(|| serde_json::json!({ "$undefined": true }));
                let result = apply_kiro_session_replay(&arg);
                match (case.get("error"), result) {
                    (Some(expected), Err(e)) => {
                        let got = e.strip_prefix("TypeError: ").unwrap_or(&e);
                        let want = expected.as_str().unwrap_or("");
                        if got != want {
                            mismatches += 1;
                            eprintln!("MISMATCH args={:?} error got={got:?} want={want:?}", args);
                        }
                    }
                    (None, Ok(out)) => {
                        if out != case["ok"] {
                            mismatches += 1;
                            eprintln!(
                                "MISMATCH args={}\n  got  {}\n  want {}",
                                arg, out, case["ok"]
                            );
                        }
                    }
                    (Some(e), Ok(out)) => {
                        mismatches += 1;
                        eprintln!("MISMATCH args={:?} expected error {e}, got {out}", args);
                    }
                    (None, Err(e)) => {
                        mismatches += 1;
                        eprintln!("MISMATCH args={:?} expected ok, got error {e}", args);
                    }
                }
            }
            "clearKiroSessionReplayStore" => {
                assert!(case.get("error").is_none());
                clear_kiro_session_replay_store();
            }
            other => panic!("unknown fn {other}"),
        }
    }

    eprintln!("total={total} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
}
