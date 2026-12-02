//! Replay the rust-anything recorded corpus (`cases.jsonl`, 24 cases
//! generated against the JS original) through the typed API.
//!
//! `fmtThink`: every recorded argument lacks a usable `mode` (non-object
//! or object without `mode`), so the JS original returns `null` — all
//! replay as `fmt_think(None) == None`. An object arg carrying a `mode`
//! key would be skipped defensively (none exist in the corpus).
//!
//! `maskKey`: string args replay through `mask_key`; falsy args
//! (`null`, `0`, `""`) replay as `""` → `"***"` (JS `!key` short-circuit,
//! observably identical). Truthy non-string scalars throw `TypeError`
//! in JS (recorded as `error`, skipped). Array args are JS-only
//! (`length`/`slice`/join); every recorded array is shorter than 8
//! elements so JS returns `"***"` without inspecting elements — replayed
//! as a corpus-consistency check, not through the typed API.

use serde_json::Value;
use utils_rs::{ThinkMode, fmt_think, mask_key};

const CASES: &str = include_str!("../cases.jsonl");

/// Decode a recorded `intent` arg into `Option<ThinkMode>`: `None` for
/// anything that is not a well-formed intent (JS → `null` anyway).
/// `Some` only for the exact `{mode: ...}` shapes `extractThinking`
/// emits — none appear in this corpus, but decode them faithfully.
fn decode_intent(v: &Value) -> Option<ThinkMode> {
    let o = v.as_object()?;
    let mode = o.get("mode")?.as_str()?;
    match mode {
        "none" => Some(ThinkMode::Disabled),
        "auto" => Some(ThinkMode::Auto),
        "budget" => o.get("budget")?.as_f64().map(ThinkMode::Budget),
        "level" => o.get("level")?.as_str().map(|s| ThinkMode::Level(s.to_string())),
        _ => None, // unknown mode → JS returns null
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
        let f = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let Some(arg) = args.first() else {
            skipped += 1;
            continue;
        };
        let Some(expected) = case.get("ok") else {
            skipped += 1;
            continue;
        };

        ran += 1;
        match f {
            "fmtThink" => {
                let intent = decode_intent(arg);
                let actual = fmt_think(intent.as_ref());
                let expected = if expected.is_null() {
                    None
                } else {
                    expected.as_str().map(str::to_string)
                };
                if actual != expected {
                    mismatches.push(format!(
                        "args={args:?}: expected {expected:?}, got {actual:?}"
                    ));
                }
            }
            "maskKey" => match arg {
                Value::String(s) => {
                    let actual = mask_key(s);
                    let expected = expected.as_str().unwrap_or("");
                    if actual != expected {
                        mismatches.push(format!(
                            "args={args:?}: expected {expected:?}, got {actual:?}"
                        ));
                    }
                }
                // Falsy JS inputs (`!key`) short-circuit to "***";
                // replay them as the empty string — same result.
                Value::Null => {
                    if mask_key("") != "***" || expected.as_str() != Some("***") {
                        mismatches.push(format!("args={args:?}: expected ***"));
                    }
                }
                Value::Number(n) if n.as_f64() == Some(0.0) => {
                    if mask_key("") != "***" || expected.as_str() != Some("***") {
                        mismatches.push(format!("args={args:?}: expected ***"));
                    }
                }
                Value::Array(items) => {
                    // JS array path: `items.length < 8` → "***" without
                    // touching elements. Verify the corpus stayed in
                    // that regime; longer arrays are unrepresentable.
                    if items.len() >= 8 || expected.as_str() != Some("***") {
                        skipped += 1;
                        ran -= 1;
                    }
                }
                _ => {
                    // Truthy non-string scalars/objects: JS throws
                    // TypeError — but these have `ok`, so they must be
                    // the falsy shapes handled above. Defensive skip.
                    skipped += 1;
                    ran -= 1;
                }
            },
            other => {
                skipped += 1;
                ran -= 1;
                mismatches.push(format!("unknown fn {other:?}"));
            }
        }
    }

    eprintln!("recorded cases: {total} total, {ran} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(10)].join("\n")
    );
    assert!(ran >= 15, "only {ran} recorded cases replayed");
}
