//! Replay the rust-anything `cases.jsonl` corpus through the real
//! typed API. Rows without `fn`/`args` (class-construction records)
//! are skipped and counted. Error comparison is modulo the port's
//! `TypeError: ` prefix; numeric comparison normalizes integral
//! floats (`0.0`) to ints (`0`).

use kimchi_strip::*;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn norm(v: &Value) -> Value {
    match v {
        Value::Number(n) => match n.as_f64() {
            Some(f) if f.fract() == 0.0 && f.abs() < 9.0e15 => Value::from(f as i64),
            _ => v.clone(),
        },
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), norm(x))).collect()),
        _ => v.clone(),
    }
}

fn norm_err(e: &str) -> &str {
    e.strip_prefix("TypeError: ").unwrap_or(e)
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut ran = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();
    for line in CASES.lines() {
        if line.trim().is_empty() { continue; }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("valid JSON case line");
        let Some(args) = case["args"].as_array() else {
            skipped += 1;
            continue;
        };
        let a = |i: usize| args.get(i).cloned().unwrap_or(Value::Null);
        let result = match case["fn"].as_str().unwrap_or_default() {
            "stripReasoningContent" => strip_reasoning_content(&a(0)),
            _ => { skipped += 1; continue; }
        };
        ran += 1;
        // kimchi corpus: `ok` is a $undefined placeholder; the real
        // expectation is `args_after[0]` (the mutated body, `post` rows).
        let post_expected = case["args_after"].as_array().and_then(|a| a.first());
        match (post_expected.or_else(|| case.get("ok")), case.get("error")) {
            (Some(expected), _) => match result {
                Ok(actual) if norm(&actual) == norm(expected) => {}
                Ok(actual) => mismatches.push(format!("{}: expected {expected}, got {actual}", case["fn"])),
                Err(e) => mismatches.push(format!("{}: expected ok {expected}, got error {e}", case["fn"])),
            },
            (_, Some(expected)) => match result {
                Err(e) if norm_err(&e) == expected.as_str().unwrap_or_default() || e == expected.as_str().unwrap_or_default() => {}
                Err(e) => mismatches.push(format!("{}: expected error {expected}, got error {e}", case["fn"])),
                Ok(actual) => mismatches.push(format!("{}: expected error {expected}, got ok {actual}", case["fn"])),
            },
            _ => { ran -= 1; skipped += 1; }
        }
    }
    assert!(mismatches.is_empty(), "divergences: {}", mismatches.join("\n"));
    assert!(ran >= 20, "only {ran}/{total} cases replayed (skipped {skipped})");
    eprintln!("total={total} ran={ran} skipped={skipped} mismatches=0");
}
