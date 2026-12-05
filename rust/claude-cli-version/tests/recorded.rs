//! Replay the rust-anything recorded corpus (`cases.jsonl`) through the
//! typed API.
//!
//! `getClaudeCliVersion` reads `CLAUDE_CLI_VERSION` (unset during test)
//! plus module state — `current`/`fallback` are only mutated by the
//! js_only mutators (`setClaudeCliFallback`, the async lookup path), so
//! the port's `Mutex` state stays at its JS defaults and the call is
//! deterministic: it returns the JS default fallback `"2.1.322"`.
//! `args` are ignored (JS takes none) — non-string args cannot occur.

use claude_cli_version::get_claude_cli_version;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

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
        if fname != "getClaudeCliVersion" {
            skipped += 1;
            continue;
        }
        let want = case.get("ok").and_then(Value::as_str).unwrap_or("");
        let got = get_claude_cli_version();
        ran += 1;
        if got != want {
            mismatches.push(format!(
                "getClaudeCliVersion(): expected {want:?}, got {got:?}"
            ));
        }
    }

    eprintln!("recorded: total={total} ran={ran} skipped={skipped}");
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    assert!(ran >= 1, "only {ran}/{total} recorded cases replayed");
}
