//! Replay the rust-anything `cases.jsonl` corpus through the real
//! typed API. Error comparisons are modulo the port's `TypeError: `
//! prefix (the corpus stores bare `Error.message`).

use qoder_cosy::*;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn norm_err(e: &str) -> &str {
    e.strip_prefix("TypeError: ").unwrap_or(e)
}

#[test]
fn recorded_cases_replay() {

    let mut total = 0usize;
    let mut ran = 0usize;
    let mut mismatches = Vec::new();
    for line in CASES.lines() {
        if line.trim().is_empty() { continue; }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("valid JSON case line");
        let args = case["args"].as_array().expect("args array");
        let result = match case["fn"].as_str().unwrap_or_default() {
            "generateMachineId" => generate_machine_id(args.first()),
            "deriveMachineId" => derive_machine_id(args.first().unwrap_or(&Value::Null), args.get(1)),
            "buildCosyHeaders" => build_cosy_headers(
                args.first().unwrap_or(&Value::Null),
                args.get(1).unwrap_or(&Value::Null),
                args.get(2).unwrap_or(&Value::Null),
                args.get(3),
            ),
            _ => continue,
        };
        ran += 1;
        match (case.get("ok"), case.get("error")) {
            (Some(expected), _) => match result {
                Ok(actual) if &actual == expected => {}
                Ok(actual) => mismatches.push(format!("{}: expected {expected}, got {actual}", case["fn"])),
                Err(e) => mismatches.push(format!("{}: expected ok {expected}, got error {e}", case["fn"])),
            },
            (_, Some(expected)) => match result {
                Err(e) if norm_err(&e) == expected.as_str().unwrap_or_default() || e == expected.as_str().unwrap_or_default() => {}
                Err(e) => mismatches.push(format!("{}: expected error {expected}, got error {e}", case["fn"])),
                Ok(actual) => mismatches.push(format!("{}: expected error {expected}, got ok {actual}", case["fn"])),
            },
            _ => { ran -= 1; }
        }
    }

    assert!(mismatches.is_empty(), "divergences: {}", mismatches.join("\n"));
    assert!(ran >= 250, "only {ran}/{total} cases replayed");
    eprintln!("total={total} ran={ran} mismatches=0");
}
