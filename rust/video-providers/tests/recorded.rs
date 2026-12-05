//! Replay the rust-anything recorded corpus (`cases.jsonl`, 36 cases
//! generated against the JS original) through the typed API.
//!
//! The typed API is `get_video_adapter(&str)`. Only recorded string args
//! are representable — non-string inputs are `ToPropertyKey`-coerced in
//! JS (arrays join, objects → `"[object Object]"`/TypeError) and are
//! skipped. Expected `ok` shapes: `null` → assert `None`; adapter
//! objects (`$function` markers) for `"openrouter"`/`"vertex"` → assert
//! the matching variant; `{}`/`$function` proto-member results
//! (`"__proto__"`, `"constructor"`, `"toString"`, …) → skipped
//! (documented divergence: typed API returns `None` for those keys).

use serde_json::Value;
use video_providers::{get_video_adapter, VideoAdapter};

const CASES: &str = include_str!("../cases.jsonl");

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
        let Some(expected) = case.get("ok") else {
            // Recorded JS throw (object with own toString, …).
            skipped += 1;
            continue;
        };
        let Some(provider) = arg.as_str() else {
            skipped += 1;
            continue;
        };
        replayed += 1;
        let got = get_video_adapter(provider);
        if expected.is_null() {
            // `null` in JS — but proto-member keys yield truthy non-null
            // shapes, never `null`, so a `null` recording means "no
            // adapter". However "__proto__"/"constructor"/… record `{}`
            // or `$function`, handled below — a `null` ok is always None.
            if got.is_some() {
                mismatches.push(format!("{case} → got {got:?}, want null"));
            }
            continue;
        }
        let Value::Object(o) = expected else {
            skipped += 1;
            continue;
        };
        if o.is_empty() || (o.len() == 1 && o.contains_key("$function")) {
            // `__proto__` → {} and Object.prototype members → $function:
            // documented divergence — typed API returns None for them.
            skipped += 1;
            continue;
        }
        // Adapter object: must be the right variant for this provider.
        let want = match provider {
            "openrouter" => Some(VideoAdapter::OpenRouter),
            "vertex" => Some(VideoAdapter::Vertex),
            _ => None,
        };
        if got != want {
            mismatches.push(format!("{case} → got {got:?}, want {want:?}"));
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    assert!(replayed >= 10, "only {replayed} cases replayed");
}
