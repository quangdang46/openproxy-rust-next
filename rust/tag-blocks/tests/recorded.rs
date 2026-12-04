//! Replay the rust-anything recorded corpus (`cases.jsonl`, 220 cases
//! generated against the JS original) through the typed API.
//!
//! The typed API is `find_tag_blocks(&str, &TagPattern, &TagPattern)`.
//! Recorded args are `(text, openTagData, closeTagData)` where the tag
//! args are `{source, flags}` regex-data objects (or JS throws). Only
//! cases where all three args are representable replay:
//!
//! - `text`: plain JSON string (non-strings make JS throw or slice
//!   arrays — skipped).
//! - tag args: plain objects with string `source` and string `flags`
//!   (missing `flags`/`source` are `ToString`'d/`undefined` in JS —
//!   those recordings are `error`s anyway and carry no `ok`).
//!
//! Everything else — `error` recordings (JS TypeErrors/SyntaxErrors for
//! malformed regex data), marker objects, non-string text — is skipped.
//! All recorded `ok` values are arrays of `{start, end, inner}`.

use serde_json::Value;
use tag_blocks::{find_tag_blocks, TagBlock, TagPattern};

const CASES: &str = include_str!("../cases.jsonl");

fn is_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
}

fn contains_marker(v: &Value) -> bool {
    is_marker(v)
        || v.as_array().is_some_and(|a| a.iter().any(contains_marker))
        || v.as_object().is_some_and(|o| o.values().any(contains_marker))
}

/// Decode a `{source, flags}` regex-data arg. `Err` = unrepresentable.
fn decode_pattern(v: &Value) -> Result<TagPattern, ()> {
    let Value::Object(o) = v else { return Err(()) };
    if o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')) {
        return Err(());
    }
    let source = o.get("source").and_then(Value::as_str).ok_or(())?;
    let flags = o.get("flags").and_then(Value::as_str).unwrap_or("");
    // JS `new RegExp` ToString's non-string source/flags; non-string
    // values here are rare fuzz — skip rather than approximate.
    if o.get("source").is_some_and(|s| !s.is_string()) {
        return Err(());
    }
    if let Some(f) = o.get("flags")
        && !f.is_string()
    {
        return Err(());
    }
    Ok(TagPattern::new(source, flags))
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
        let Some(expected) = case.get("ok") else {
            // Recorded JS throw.
            skipped += 1;
            continue;
        };
        if args.iter().any(contains_marker) {
            skipped += 1;
            continue;
        }
        let (Some(text), Some(open), Some(close)) =
            (args.first(), args.get(1), args.get(2))
        else {
            skipped += 1;
            continue;
        };
        let Some(text) = text.as_str() else {
            skipped += 1;
            continue;
        };
        let (Ok(open), Ok(close)) = (decode_pattern(open), decode_pattern(close)) else {
            skipped += 1;
            continue;
        };
        replayed += 1;
        match find_tag_blocks(text, &open, &close) {
            Ok(blocks) => {
                let got: Vec<Value> = blocks
                    .iter()
                    .map(|b| {
                        serde_json::json!({
                            "start": b.start,
                            "end": b.end,
                            "inner": b.inner,
                        })
                    })
                    .collect();
                let got = Value::Array(got);
                if got != *expected {
                    mismatches.push(format!("{case} → got {got:?}"));
                }
            }
            Err(e) => {
                mismatches.push(format!("{case} → unexpected Err {e}"));
            }
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    // The corpus is ~all error fuzz; the 3 well-formed cases replay.
    assert!(replayed >= 3, "only {replayed} cases replayed");
}
