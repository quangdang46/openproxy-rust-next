//! Replay the rust-anything recorded corpus (`cases.jsonl`, 24 cases)
//! through the typed API.
//!
//! Every case passes an unfinshed-shaped input (no `finished` member),
//! so `finishOnceStep` always expects `{finished:true, invoked:true}`
//! and `hasFinished` always expects `false`. The corpus contains no
//! finished-state transition, marker objects or JS throws: those paths
//! are covered by `tests/unit.rs`.

use executors_deepseek_web_done_terminator::{GuardState, finish_once_step, has_finished};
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
        let function = case["fn"].as_str().expect("fn name");
        let args = case["args"].as_array().expect("args array");
        assert_eq!(args.len(), 1);
        let expected = &case["ok"];

        replayed += 1;
        let state = GuardState::from_value(&args[0]);
        let actual = match function {
            "finishOnceStep" => finish_once_step(&state).to_value(),
            "hasFinished" => Value::Bool(has_finished(&state)),
            other => panic!("unknown recorded export: {other}"),
        };
        if actual != *expected {
            mismatches += 1;
            eprintln!("MISMATCH {function} args={:?} expected={expected} got={actual}", args[0]);
        }
    }

    eprintln!("total={total} replayed={replayed} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
    assert_eq!(replayed, total, "every recorded case should replay");
    assert!(replayed >= 24, "the recorded corpus must not silently decay");
}
