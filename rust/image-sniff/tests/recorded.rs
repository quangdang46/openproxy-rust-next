//! Replay the rust-anything recorded corpus (`cases.jsonl`, 1 064 cases
//! generated against the JS original) through the typed `&[u8]` API.
//!
//! Only `{"$buffer": […]}` arguments are representable: a Node `Buffer`
//! is exactly the receiver the typed API models. `{"$bytes": […]}`
//! (`Uint8Array` — no `readUInt*` methods, `toString` joins with `,`),
//! plain arrays (same join semantics), strings, numbers, `null`,
//! `undefined` and every `"error"` case exercise JS-only receiver
//! coercions and are skipped — see the module docs in `src/lib.rs`.

use image_sniff_rs::{sniff_image_dimensions, sniff_image_format};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// Decode a `{"$buffer": [u8…]}` marker into bytes. Anything else —
/// including `{"$bytes": …}` — is `None` (unrepresentable).
fn decode_buffer(v: &Value) -> Option<Vec<u8>> {
    let o = v.as_object()?;
    if o.len() != 1 {
        return None;
    }
    let arr = o.get("$buffer")?.as_array()?;
    arr.iter()
        .map(|n| u8::try_from(n.as_u64()?).ok())
        .collect()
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
        if case.get("error").is_some()
            || !matches!(f, "sniffImageFormat" | "sniffImageDimensions")
        {
            skipped += 1;
            continue;
        }
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let Some(bytes) = args.first().and_then(decode_buffer) else {
            skipped += 1;
            continue;
        };
        let expected = case.get("ok").cloned().unwrap_or(Value::Null);

        ran += 1;
        match f {
            "sniffImageFormat" => {
                let actual = sniff_image_format(&bytes);
                let actual_json = actual.map_or(Value::Null, |f| Value::String(f.as_str().into()));
                if actual_json != expected {
                    mismatches.push(format!(
                        "sniffImageFormat len={}: expected {expected}, got {actual_json}",
                        bytes.len()
                    ));
                }
            }
            _ => {
                let actual = sniff_image_dimensions(&bytes);
                // Compare field-wise: the JS jpeg branch emits
                // `{height, width}` key order — unobservable in the
                // typed struct (see module docs).
                let ok = match (&actual, &expected) {
                    (None, Value::Null) => true,
                    (Some(d), Value::Object(o)) => {
                        o.get("width").and_then(Value::as_u64) == Some(d.width as u64)
                            && o.get("height").and_then(Value::as_u64) == Some(d.height as u64)
                    }
                    _ => false,
                };
                if !ok {
                    mismatches.push(format!(
                        "sniffImageDimensions len={}: expected {expected}, got {actual:?}",
                        bytes.len()
                    ));
                }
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
    // Guard against the harness silently decaying to zero coverage.
    assert!(ran >= 900, "only {ran} recorded cases replayed");
}
