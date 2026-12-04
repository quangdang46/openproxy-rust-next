//! Replay the rust-anything recorded corpus (`cases.jsonl`, generated
//! against the JS original) through the typed API.
//!
//! Return kinds: `normalizeMessages`/`truncate` → `Value`;
//! `normalizeContent`/`extractText`/`lastUserText`/`stableHash`/
//! `stableChatRecordId` → `String`; `isBillingBlock` → `bool`.
//! Non-scalar `ok` markers (e.g. `$utf16` lone surrogates) on the
//! scalar-returning fns are skipped — unrepresentable in the typed
//! API. `stableHash(prefix, ...parts)` is variadic: recorded `args`
//! flatten the rest params, so `parts` is `args[1..]`.
//! `port::` honors wire markers in args verbatim. Error strings keep
//! the port's JS-style `<Name>Error: ` prefix; the recording stores
//! the bare `Error.message`.

use executors_qoder::{
    extract_text, is_billing_block, last_user_text, normalize_content, normalize_messages,
    stable_chat_record_id, stable_hash, truncate,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

/// Strip a leading `<Name>Error: ` prefix.
fn js_error_message(e: &str) -> &str {
    if let Some((head, tail)) = e.split_once(": ")
        && head.ends_with("Error")
    {
        return tail;
    }
    e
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
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let fn_name = case.get("fn").and_then(Value::as_str).unwrap_or("");

        // Scalar-returning fns: skip non-scalar `ok` markers.
        let scalar_fn = matches!(
            fn_name,
            "normalizeContent" | "extractText" | "lastUserText" | "stableHash"
                | "stableChatRecordId" | "isBillingBlock"
        );
        if scalar_fn && case.get("error").is_none() {
            let ok = case.get("ok");
            let scalar_ok = match fn_name {
                "isBillingBlock" => ok.is_some_and(Value::is_boolean),
                _ => ok.is_some_and(Value::is_string),
            };
            if !scalar_ok {
                skipped += 1;
                continue;
            }
        }

        // Normalize every result to Result<Value, String>.
        let actual: Result<Value, String> = match fn_name {
            "normalizeMessages" if !args.is_empty() => normalize_messages(&args[0]),
            "normalizeContent" if !args.is_empty() => {
                normalize_content(&args[0]).map(Value::String)
            }
            "extractText" if !args.is_empty() => extract_text(&args[0]).map(Value::String),
            "lastUserText" if !args.is_empty() => last_user_text(&args[0]).map(Value::String),
            "stableHash" if !args.is_empty() => stable_hash(&args[0], Some(&args[1..]))
                .map(Value::String),
            "stableChatRecordId" if args.len() >= 4 => stable_chat_record_id(
                &args[0], &args[1], &args[2], &args[3],
            )
            .map(Value::String),
            "truncate" if args.len() >= 2 => truncate(&args[0], &args[1]),
            "isBillingBlock" if !args.is_empty() => {
                is_billing_block(&args[0]).map(Value::Bool)
            }
            other => {
                skipped += 1;
                eprintln!("unknown fn {other}");
                continue;
            }
        };
        ran += 1;

        if let Some(expected_err) = case.get("error").and_then(Value::as_str) {
            match &actual {
                Err(e) if js_error_message(e) == expected_err => {}
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Err({e:?})"
                )),
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected error {expected_err:?}, got Ok({v})"
                )),
            }
        } else {
            let expected = case.get("ok").cloned().unwrap_or(Value::Null);
            match &actual {
                Ok(v) if *v == expected => {}
                Ok(v) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got {v}"
                )),
                Err(e) => mismatches.push(format!(
                    "fn={fn_name} args={args:?}: expected {expected}, got Err({e})"
                )),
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
    assert!(ran > 0, "no recorded cases replayed");
}
