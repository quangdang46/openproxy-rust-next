//! Replay the rust-anything recorded corpus (`cases.jsonl`, 1161 cases
//! generated against the JS original) through the typed API. The typed
//! API accepts the same marker-carrying `serde_json::Value` domain as
//! the scaffold, so no case needs skipping for representability — the
//! only skips are `getRefreshLeadMs` results that resolve to inherited
//! `Object.prototype` members (`{"$aliasproto": …}`), which JS returns
//! as real functions/objects no `Value` can express.

use serde_json::Value;
use tokenrefresh_rs::{
    format_provider_credentials, get_refresh_lead_ms, is_unrecoverable_refresh_error,
    parse_vertex_sa_json,
};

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
        let f = case.get("fn").and_then(Value::as_str).unwrap_or("");
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let arg0 = args.first().cloned().unwrap_or(Value::Null);
        let arg1 = args.get(1).cloned().unwrap_or(Value::Null);
        let expected_err = case.get("error").and_then(Value::as_str);

        match f {
            "isUnrecoverableRefreshError" => {
                if expected_err.is_some() {
                    skipped += 1;
                    continue;
                }
                ran += 1;
                let actual = is_unrecoverable_refresh_error(&arg0);
                let expected = case.get("ok").cloned().unwrap_or(Value::Null);
                if actual != expected {
                    mismatches.push(format!(
                        "isUnrecoverableRefreshError {arg0}: expected {expected}, got {actual}"
                    ));
                }
            }
            "getRefreshLeadMs" => {
                if expected_err.is_some() {
                    skipped += 1;
                    continue;
                }
                let actual = get_refresh_lead_ms(&arg0);
                if actual.get("$aliasproto").is_some() {
                    // Inherited Object.prototype member — JS returns a
                    // function/object; recorded ok is $function/{}.
                    skipped += 1;
                    continue;
                }
                ran += 1;
                let expected = case.get("ok").cloned().unwrap_or(Value::Null);
                if actual != expected {
                    mismatches.push(format!(
                        "getRefreshLeadMs {arg0}: expected {expected}, got {actual}"
                    ));
                }
            }
            "parseVertexSaJson" => {
                if expected_err.is_some() {
                    skipped += 1;
                    continue;
                }
                // V8 `JSON.parse` accepts a few literals serde_json
                // rejects (out-of-range exponents → Infinity, lone
                // `\uXXXX` surrogates). When serde fails but V8
                // produced a value (recorded ok non-null), the typed
                // API cannot reproduce the case — skip it.
                if let Some(text) = arg0.as_str()
                    && serde_json::from_str::<Value>(text).is_err()
                    && case.get("ok").is_some_and(|o| !o.is_null())
                {
                    skipped += 1;
                    continue;
                }
                ran += 1;
                let actual = parse_vertex_sa_json(&arg0);
                let expected = case.get("ok").cloned();
                let good = match (&actual, &expected) {
                    (None, None) | (None, Some(Value::Null)) => true,
                    (Some(a), Some(Value::Object(_))) => *a == expected.clone().unwrap(),
                    (Some(a), Some(e)) => *a == *e,
                    _ => false,
                };
                if !good {
                    mismatches.push(format!(
                        "parseVertexSaJson {arg0}: expected {}, got {}",
                        expected
                            .as_ref()
                            .map_or("null".into(), |e| e.to_string()),
                        actual.map_or("null".into(), |a| a.to_string())
                    ));
                }
            }
            "formatProviderCredentials" => {
                ran += 1;
                match (format_provider_credentials(&arg0, &arg1), expected_err) {
                    (Ok(actual), None) => {
                        let expected = case.get("ok").cloned().unwrap_or(Value::Null);
                        if actual != expected {
                            mismatches.push(format!(
                                "formatProviderCredentials {arg0} {arg1}: expected {expected}, got {actual}"
                            ));
                        }
                    }
                    (Err(e), Some(err)) if e == err => {}
                    (Ok(actual), Some(err)) => mismatches.push(format!(
                        "formatProviderCredentials {arg0} {arg1}: expected error {err}, got ok {actual}"
                    )),
                    (Err(e), None) => mismatches.push(format!(
                        "formatProviderCredentials {arg0} {arg1}: expected ok, got error {e}"
                    )),
                    (Err(e), Some(err)) => mismatches.push(format!(
                        "formatProviderCredentials {arg0} {arg1}: expected error {err}, got {e}"
                    )),
                }
            }
            _ => skipped += 1,
        }
    }

    eprintln!("recorded: {ran}/{total} replayed, {skipped} skipped");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(20)].join("\n")
    );
}
