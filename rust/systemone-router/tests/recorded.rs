//! Replay the rust-anything recorded corpus (`cases.jsonl`, 217 cases
//! generated against the JS original) through the typed API.
//!
//! The port honors wire markers (`$undefined`, `$utf16`, `$num`,
//! `$bigint`, `$date`, `$map`, `$set`, `$bytes`, `$buffer`,
//! `$aliasproto`, `$utf16obj`) natively, so marker args replay
//! verbatim. Expected outputs compare as `serde_json::Value`s
//! (markers included). Error strings keep the `"TypeError: "`
//! prefix; corpus errors are V8 messages without it — stripped
//! before comparing.

use serde_json::Value;
use systemonerouter_rs::{
    build_choice_criteria, extract_prompt_state, order_models_by_choice,
    parse_system_one_route_answer,
};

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
            "extractPromptState" => {
                let mc = args.get(1);
                extract_prompt_state(&args[0], mc)
            }
            "buildChoiceCriteria" => build_choice_criteria(&args[0]),
            "parseSystemOneRouteAnswer" => parse_system_one_route_answer(&args[0]),
            "orderModelsByChoice" => order_models_by_choice(&args[0], &args[1]),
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
