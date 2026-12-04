//! Replay the rust-anything recorded corpus (`cases.jsonl`, 233 cases
//! generated against the JS original `dedupeTools` wrapper) through the
//! typed API.
//!
//! Cases that exercise JS-only values the typed domain cannot express —
//! wire-marker objects (`$undefined`, `$num`, `$utf16`, …), a `null`
//! options object (JS throws `TypeError`), or thrown results — are
//! skipped and counted, not failed. Everything representable must match
//! the recorded `{tools, stripped}` output exactly.

use serde_json::Value;
use tooldeduper_rs::{DedupeOptions, dedupe_tools};

const CASES: &str = include_str!("../cases.jsonl");

/// True when `v` contains a rust-anything wire-marker object
/// (single-key object whose key starts with `$`).
fn has_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            (o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
                || o.values().any(has_marker)
        }
        Value::Array(a) => a.iter().any(has_marker),
        _ => false,
    }
}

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

        let expected = match case.get("ok") {
            Some(ok) if !has_marker(ok) => ok.clone(),
            _ => {
                skipped += 1;
                continue;
            }
        };
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let tools = args.first().cloned().unwrap_or(Value::Null);
        // `opts` absent or `{"$undefined":true}` → JS default `{}` → None.
        // `opts: null` → JS throws TypeError → unrepresentable → skip.
        let opts_raw = args.get(1);
        if has_marker(&tools) || opts_raw.is_some_and(has_marker) {
            skipped += 1;
            continue;
        }
        let opts = match opts_raw {
            None => None,
            Some(v) if v.is_object() => Some(DedupeOptions::from_value(v)),
            // Non-object non-null opts (string/number/bool/array): JS reads
            // properties → undefined → behaves like {}. `from_value`
            // yields all-None for non-objects too.
            Some(v) if !v.is_null() => Some(DedupeOptions::from_value(v)),
            Some(_) => {
                skipped += 1;
                continue;
            }
        };

        ran += 1;
        let out = dedupe_tools(&tools, opts.as_ref());
        let actual = serde_json::json!({
            "tools": out.tools,
            "stripped": out.stripped,
        });
        if actual != expected {
            mismatches.push(format!(
                "args={:?}: expected {}, got {}",
                case.get("args"),
                serde_json::to_string(&expected).unwrap(),
                serde_json::to_string(&actual).unwrap()
            ));
        }
    }

    eprintln!(
        "recorded cases: {total} total, {ran} replayed, {skipped} skipped (JS-only values)"
    );
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    // Guard against the harness silently decaying to zero coverage.
    assert!(ran >= 200, "only {ran} recorded cases replayed");
}
