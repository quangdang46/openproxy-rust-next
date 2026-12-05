//! Replay the rust-anything recorded corpus (`cases.jsonl`, 74 cases
//! generated against the JS original) through the typed API.
//!
//! Typed API vs recorded args:
//! - `sha1Hex`/`sha256Hex`: JS string args hash their UTF-8 bytes —
//!   replayed as `arg.as_bytes()`. `$bytes`/`$buffer` marker args map
//!   to their byte arrays. Other shapes (the Node TypeError cases) are
//!   unrepresentable in `&[u8]` → skipped.
//! - `crc32`: only plain JSON arrays of byte values replay exactly
//!   (JS `ToInt32` per element); strings use JS's per-char digit
//!   semantics which `&[u8]` deliberately does not reproduce → string
//!   args are skipped (documented divergence). Primitives → JS
//!   `bytes.length` is undefined → crc of nothing = 0 → replayed as
//!   empty slice.
//! - `buildRelayUrl`/`netlifyHeaders`: string args replay; non-strings
//!   are `ToString`-coerced in JS → skipped.
//! - `buildRelayFunctionZip`/`buildIndexFile`: no args; compare the
//!   recorded `$buffer`/`$bytes` arrays and hex digests.

use serde_json::Value;
use network_lib::{
    build_index_file, build_relay_function_zip, build_relay_url, crc32, netlify_headers,
    sha1_hex, sha256_hex,
};

const CASES: &str = include_str!("../cases.jsonl");

/// One element → byte for `hash_update_bytes`: JS numbers via
/// `trunc().rem_euclid(256)` (non-finite → 0); anything else → 0.
fn hash_elem(n: &Value) -> u8 {
    match n.as_f64() {
        Some(f) if f.is_finite() => f.trunc().rem_euclid(256.0) as u8,
        _ => 0,
    }
}

/// One element → bits for the crc32 `ToInt32` path: numbers and
/// numeric strings coerce; everything else → 0. Only the low byte
/// reaches the CRC table.
fn crc_elem(n: &Value) -> u8 {
    let v = match n {
        Value::Number(x) => x.as_f64(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        _ => None,
    };
    match v {
        Some(f) if f.is_finite() => f.trunc().rem_euclid(256.0) as u8,
        _ => 0,
    }
}

/// Byte extraction for `crypto.hash.update` inputs: JSON string →
/// UTF-8 bytes; `{"$bytes":[…]}`/`{"$buffer":[…]}` or plain number
/// array → bytes. `None` = unrepresentable (JS TypeError cases).
fn hash_arg_bytes(v: &Value) -> Option<Vec<u8>> {
    match v {
        Value::String(s) => Some(s.as_bytes().to_vec()),
        Value::Array(items) => Some(items.iter().map(hash_elem).collect()),
        Value::Object(o) if o.len() == 1 => {
            let arr = o.get("$bytes").or_else(|| o.get("$buffer"))?.as_array()?;
            Some(arr.iter().map(hash_elem).collect())
        }
        _ => None,
    }
}

/// Byte extraction for `crc32`: same carriers as `hash_arg_bytes` but
/// with `ToInt32` element coercion.
fn crc_arg_bytes(v: &Value) -> Option<Vec<u8>> {
    match v {
        Value::String(_) => None, // divergent JS string semantics
        Value::Array(items) => Some(items.iter().map(crc_elem).collect()),
        Value::Object(o) if o.len() == 1 => {
            let arr = o.get("$bytes").or_else(|| o.get("$buffer"))?.as_array()?;
            Some(arr.iter().map(crc_elem).collect())
        }
        _ => None,
    }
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
        let Some(fn_name) = case.get("fn").and_then(Value::as_str) else {
            skipped += 1;
            continue;
        };
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let Some(expected) = case.get("ok") else {
            skipped += 1; // recorded JS throw
            continue;
        };

        match fn_name {
            "sha1Hex" | "sha256Hex" => {
                let Some(bytes) = args.first().and_then(hash_arg_bytes) else {
                    skipped += 1;
                    continue;
                };
                replayed += 1;
                let got = if fn_name == "sha1Hex" {
                    Value::String(sha1_hex(&bytes))
                } else {
                    Value::String(sha256_hex(&bytes))
                };
                if &got != expected {
                    mismatches.push(format!("{case}\n  got {got}, want {expected}"));
                }
            }
            "crc32" => {
                // Replayable inputs: byte arrays / `$bytes`/`$buffer`
                // markers (JS `ToInt32`s each element — byte values
                // match `&[u8]`), and primitives/plain objects whose
                // `.length` is undefined → JS crc of nothing = 0.
                // Strings use divergent per-char-digit JS semantics
                // (documented) → skipped; plain objects with a `length`
                // key or null (JS throws) → skipped conservatively.
                let arg = args.first();
                let bytes: Option<Vec<u8>> = match arg {
                    Some(Value::String(_)) | Some(Value::Null) => None,
                    Some(Value::Object(o))
                        if o.len() == 1
                            && (o.contains_key("$bytes") || o.contains_key("$buffer")) =>
                    {
                        crc_arg_bytes(arg.unwrap())
                    }
                    Some(Value::Object(_)) => None,
                    Some(_) => crc_arg_bytes(arg.unwrap()),
                    None => Some(Vec::new()),
                };
                let Some(bytes) = bytes else {
                    skipped += 1;
                    continue;
                };
                replayed += 1;
                let got = Value::from(crc32(&bytes));
                // JS returns a number; compare numerically.
                if got.as_u64() != expected.as_u64() {
                    mismatches.push(format!("{case}\n  got {got}, want {expected}"));
                }
            }
            "buildRelayUrl" => {
                let Some(s) = args.first().and_then(Value::as_str) else {
                    skipped += 1;
                    continue;
                };
                replayed += 1;
                let got = Value::String(build_relay_url(s));
                if &got != expected {
                    mismatches.push(format!("{case}\n  got {got}, want {expected}"));
                }
            }
            "netlifyHeaders" => {
                // JS `Bearer ${token}` — string args replay; others
                // are ToString-coerced → skipped.
                let Some(s) = args.first().and_then(Value::as_str) else {
                    skipped += 1;
                    continue;
                };
                replayed += 1;
                let headers = netlify_headers(s);
                let got = Value::Object(
                    headers
                        .into_iter()
                        .map(|(k, v)| (k, Value::String(v)))
                        .collect(),
                );
                if &got != expected {
                    mismatches.push(format!("{case}\n  got {got}, want {expected}"));
                }
            }
            "buildRelayFunctionZip" => {
                replayed += 1;
                let z = build_relay_function_zip();
                let want_zip: Vec<u8> = expected
                    .get("zip")
                    .and_then(|z| z.get("$buffer"))
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .map(|n| n.as_u64().unwrap_or(0) as u8)
                            .collect()
                    })
                    .unwrap_or_default();
                let want_sha = expected.get("sha256").and_then(Value::as_str);
                if z.zip != want_zip || Some(z.sha256.as_str()) != want_sha {
                    mismatches.push(format!("{case}\n  zip/sha256 mismatch"));
                }
            }
            "buildIndexFile" => {
                replayed += 1;
                let idx = build_index_file();
                let want_content: Vec<u8> = expected
                    .get("content")
                    .and_then(|c| c.get("$bytes"))
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .map(|n| n.as_u64().unwrap_or(0) as u8)
                            .collect()
                    })
                    .unwrap_or_default();
                let want_sha1 = expected.get("sha1").and_then(Value::as_str);
                if idx.content != want_content || Some(idx.sha1.as_str()) != want_sha1 {
                    mismatches.push(format!("{case}\n  content/sha1 mismatch"));
                }
            }
            _ => {
                skipped += 1;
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
    // The corpus is mostly fuzz args that hit the JS TypeError paths or
    // divergent string semantics; ~14 cases are representable.
    assert!(replayed >= 12, "only {replayed} cases replayed");
}
