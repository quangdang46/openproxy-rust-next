//! Replay the rust-anything recorded corpus (`cases.jsonl`, 431 cases
//! generated against the JS original) through the typed API.
//!
//! Args are plain JSON + wire markers; the port honors markers
//! natively, so everything replays verbatim. Expected `ok` compares
//! as `serde_json::Value`; error strings keep the `"TypeError: "`
//! prefix the port emits where the source throws a TypeError — the
//! corpus stores V8 messages without it, so the prefix is stripped
//! before comparing. Non-TypeError messages compare verbatim.

use deepseek_pow_rs::{find_deep_seek_pow_nonce, solve_deep_seek_pow};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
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

        replayed += 1;
        let result: Result<Value, String> = match f {
            "findDeepSeekPowNonce" => {
                find_deep_seek_pow_nonce(&args[0], &args[1], &args[2])
            }
            "solveDeepSeekPow" => solve_deep_seek_pow(
                &args[0], &args[1], &args[2], &args[3], &args[4],
            ),
            other => panic!("unknown fn {other}"),
        };

        match (case.get("error"), result) {
            (Some(expected), Err(e)) => {
                let got = e.strip_prefix("TypeError: ").unwrap_or(&e);
                let want = expected.as_str().unwrap_or("");
                if got != want {
                    mismatches += 1;
                    eprintln!("MISMATCH {f} args={args:?} error got={got:?} want={want:?}");
                }
            }
            (None, Ok(out)) => {
                if out != case["ok"] {
                    mismatches += 1;
                    eprintln!(
                        "MISMATCH {f} args={args:?}\n  got  {}\n  want {}",
                        out, case["ok"]
                    );
                }
            }
            (Some(e), Ok(out)) => {
                mismatches += 1;
                eprintln!("MISMATCH {f} args={args:?} expected error {e}, got {out}");
            }
            (None, Err(e)) => {
                mismatches += 1;
                eprintln!("MISMATCH {f} args={args:?} expected ok, got error {e}");
            }
        }
    }

    eprintln!("total={total} replayed={replayed} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
}
