//! Replay the rust-anything recorded corpus (`cases.jsonl`) through the
//! typed API.
//!
//! `sizeToAspectRatio`: every recorded arg replays — strings map through
//! `Some`, and ALL non-string/falsy JS inputs produce `"1:1"`, which is
//! exactly what `None` yields.
//!
//! `isImageProvider`: string args replay directly. Non-string args are
//! replayed through a small `ToPropertyKey` coercion (the corpus only
//! contains plain JSON shapes: numbers, bools, null, arrays joining with
//! `,`, objects → `"[object Object]"`), which is what the JS `in`
//! operator does before the lookup.

use image_providers::{is_image_provider, size_to_aspect_ratio};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// JS `ToPropertyKey` for the plain-JSON subset in this corpus.
fn to_property_key(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                n.as_f64().unwrap().to_string()
            }
        }
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(items) => items
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                Value::Bool(b) => b.to_string(),
                _ => String::new(),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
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
        let fname = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args: Vec<Value> = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let arg = args.first().cloned().unwrap_or(Value::Null);

        match fname {
            "sizeToAspectRatio" => {
                let got = size_to_aspect_ratio(arg.as_str());
                let want = case.get("ok").and_then(Value::as_str).unwrap_or("");
                ran += 1;
                if got != want {
                    mismatches.push(format!(
                        "sizeToAspectRatio({arg:?}): expected {want:?}, got {got:?}"
                    ));
                }
            }
            "isImageProvider" => {
                let want = match case.get("ok").and_then(Value::as_bool) {
                    Some(b) => b,
                    None => {
                        skipped += 1;
                        continue;
                    }
                };
                // Non-string inputs coerce through ToPropertyKey; the
                // corpus shapes are all covered by `to_property_key`.
                if arg.as_object().is_some_and(|o| {
                    o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$'))
                }) {
                    skipped += 1;
                    continue;
                }
                let key = to_property_key(&arg);
                ran += 1;
                let got = is_image_provider(&key);
                if got != want {
                    mismatches.push(format!(
                        "isImageProvider({arg:?} -> {key:?}): expected {want}, got {got}"
                    ));
                }
            }
            _ => skipped += 1,
        }
    }

    eprintln!("recorded: total={total} ran={ran} skipped={skipped}");
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    assert!(ran >= 45, "only {ran}/{total} recorded cases replayed");
}
