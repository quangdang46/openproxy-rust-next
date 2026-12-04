//! Replay the rust-anything recorded corpus (`cases.jsonl`, 502 cases
//! generated against the JS original) through the typed API.
//!
//! All six exports take/return `serde_json::Value` (JS-coerced
//! arguments), so every recorded arg replays verbatim — wire markers
//! included — and `ok`/`error` compare directly. `error` records
//! assert `Err` with the exact `err.message` string.

use mitm::{
    apply_antigravity_ide_version_override, extract_model, get_tool_for_host,
    is_chat_request, quote_ps, rewrite_antigravity_user_agent,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn arg(args: &[Value], i: usize) -> Value {
    args.get(i).cloned().unwrap_or(Value::Null)
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case is JSON");
        let Some(fn_name) = case.get("fn").and_then(Value::as_str) else {
            continue;
        };
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();

        let result: Result<Value, String> = match fn_name {
            "rewriteAntigravityUserAgent" => {
                rewrite_antigravity_user_agent(arg(&args, 0), arg(&args, 1))
            }
            "applyAntigravityIdeVersionOverride" => apply_antigravity_ide_version_override(
                arg(&args, 0),
                arg(&args, 1),
                arg(&args, 2),
            ),
            "getToolForHost" => get_tool_for_host(arg(&args, 0)),
            "isChatRequest" => is_chat_request(arg(&args, 0), arg(&args, 1)),
            "extractModel" => extract_model(arg(&args, 0), arg(&args, 1)),
            "quotePs" => quote_ps(arg(&args, 0)),
            _ => continue,
        };
        replayed += 1;

        match (result, case.get("ok"), case.get("error")) {
            (Ok(g), Some(expected), _) => {
                if &g != expected {
                    mismatches.push(format!("{case}\n  got {g}, want {expected}"));
                }
            }
            (Err(e), _, Some(Value::String(ee))) => {
                if &e != ee {
                    mismatches.push(format!("{case}\n  got Err({e}), want Err({ee})"));
                }
            }
            (Ok(g), None, Some(_)) => {
                mismatches.push(format!("{case}\n  got Ok({g}), want error"));
            }
            (Err(e), Some(_), None) => {
                mismatches.push(format!("{case}\n  got Err({e}), want ok"));
            }
            _ => {}
        }
    }

    eprintln!("total={total} replayed={replayed} mismatches={}", mismatches.len());
    for m in mismatches.iter().take(30) {
        eprintln!("{m}");
    }
    assert!(mismatches.is_empty(), "{} mismatches", mismatches.len());
}
