//! Replay the rust-anything recorded corpus (`cases.jsonl`, 38 cases
//! generated against the JS original) through the typed API.
//!
//! The typed API takes `&str`; the JS original coerces its argument with
//! `String(v)`. This harness reproduces that coercion for plain JSON
//! values (string/number/bool/null/array/plain-object) — marker objects
//! (`$utf16`, `$num`, …) cannot appear in `String()` position for URL
//! parsing anyway and are skipped. `ok` results are booleans; `error`
//! cases (none expected for this export) are skipped.

use headroom::is_loopback_headroom_url;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// JS `String(v)` / `v + ""` for the JSON-representable subset. Returns
/// `None` for wire-marker objects (unreachable for this export's domain).
fn js_to_string(v: &Value) -> Option<String> {
    fn inner(v: &Value, out: &mut String) -> Option<()> {
        match v {
            Value::String(s) => out.push_str(s),
            Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Null => out.push_str("null"),
            Value::Number(n) => {
                // JS number→string. For URL-parsing purposes only the
                // presence/absence of "://" matters; Rust's Display never
                // emits a scheme, matching JS for every recorded case.
                out.push_str(&n.to_string());
            }
            Value::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    match item {
                        Value::Null => {}
                        other => inner(other, out)?,
                    }
                }
            }
            Value::Object(o) => {
                // Single-key marker objects (`$num`, `$utf16`, …) are not
                // representable; plain objects → "[object Object]".
                if o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')) {
                    return None;
                }
                out.push_str("[object Object]");
            }
        }
        Some(())
    }
    let mut s = String::new();
    inner(v, &mut s)?;
    Some(s)
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case is JSON");
        let Some(args) = case.get("args").and_then(Value::as_array) else {
            skipped += 1;
            continue;
        };
        let Some(arg) = args.first() else {
            skipped += 1;
            continue;
        };
        let Some(expected) = case.get("ok").and_then(Value::as_bool) else {
            // Recorded JS throw — unrepresentable in the typed API.
            skipped += 1;
            continue;
        };
        let Some(input) = js_to_string(arg) else {
            skipped += 1;
            continue;
        };
        replayed += 1;
        let actual = is_loopback_headroom_url(&input);
        if actual != expected {
            mismatches.push(format!("{case} → got {actual}, want {expected}"));
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    // The corpus is small but must not silently decay.
    assert!(replayed >= 30, "only {replayed} cases replayed");
}
