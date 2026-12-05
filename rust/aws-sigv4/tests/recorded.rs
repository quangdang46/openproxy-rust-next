//! Replay the 61 recorded rust-anything cases (`cases.jsonl`, generated
//! against the JS original) through the real typed API.
//!
//! Skipped cases are those whose JS-only coercions the typed API cannot
//! express (non-string args, JS `ToString` on objects, wire markers other
//! than the decoded `$date`/`$bytes`/`$utf16`/`$undefined` subset). Each
//! skip is counted and asserted so the harness cannot silently decay.

use awssigv4_rs::{
    Body, Decoded, SignError, SignRequest, SigningTime, escape_uri, escape_uri_arg,
    request_from_json, sign_aws_request,
};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn outcome(case: &Value) -> String {
    case.get("ok")
        .map(|v| {
            if v.is_string() {
                format!("ok:{}", v.as_str().unwrap_or_default())
            } else {
                format!("ok:{}", serde_json::to_string(v).unwrap_or_default())
            }
        })
        .unwrap_or_else(|| format!("err:{}", case["error"].as_str().unwrap_or_default()))
}

fn sign_outcome(decoded: Decoded<SignRequest>) -> Result<String, String> {
    match decoded {
        Decoded::Skip => Err("__skip__".to_string()),
        Decoded::Error(e) => Err(e.message().to_string()),
        Decoded::Value(req) => match req.method.as_str() {
            "\u{0}MISSING\u{0}" => Err(SignError::MissingMethod.message().to_string()),
            "\u{0}NULL\u{0}" => Err(SignError::NullMethod.message().to_string()),
            _ => sign_aws_request(&req)
                .map(|h| format!("ok:{}", serde_json::to_string(&h.to_value()).unwrap()))
                .map_err(|e| e.message().to_string()),
        },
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
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        let args = case["args"].as_array().expect("args array");
        let expected = outcome(&case);

        let actual = match case["fn"].as_str().unwrap_or_default() {
            "escapeUri" => match escape_uri_arg(&args[0]) {
                Decoded::Value(s) => format!("ok:{}", escape_uri(&s)),
                Decoded::Error(e) => format!("err:{}", e.message()),
                Decoded::Skip => {
                    skipped += 1;
                    continue;
                }
            },
            "signAwsRequest" => match sign_outcome(request_from_json(&args[0])) {
                Ok(v) => v,
                Err(e) if e == "__skip__" => {
                    skipped += 1;
                    continue;
                }
                Err(e) => format!("err:{e}"),
            },
            other => panic!("unknown export {other}"),
        };

        replayed += 1;
        if actual != expected {
            mismatches.push(format!(
                "fn={} args={} expected={expected} got={actual}",
                case["fn"], args[0]
            ));
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped={skipped} mismatches={}",
        mismatches.len()
    );
    assert!(
        mismatches.is_empty(),
        "total={total} replayed={replayed} skipped={skipped}; recorded divergences:\n{}",
        mismatches.join("\n")
    );
    assert_eq!(total, 61, "corpus size changed");
    assert!(replayed >= 44, "replay coverage decayed: {replayed}");
    assert!(skipped <= 17, "unexpected skip count: {skipped}");
}

#[test]
fn escape_uri_marker_decoding() {
    let marker: Value = serde_json::from_str(r#"{"$utf16":[97,98]}"#).unwrap();
    assert_eq!(escape_uri_arg(&marker), Decoded::Value("ab".to_string()));
    let lone: Value = serde_json::from_str(r#"{"$utf16":[55296]}"#).unwrap();
    assert_eq!(
        escape_uri_arg(&lone),
        Decoded::Error(SignError::Bare("URI malformed".to_string()))
    );
}

#[test]
fn typed_request_decoder_rejects_js_only_coercions() {
    let number: Value = serde_json::from_str("5").unwrap();
    assert_eq!(
        request_from_json(&number),
        Decoded::Error(SignError::MissingCredentials)
    );
    let missing_secret: Value = serde_json::from_str(
        r#"{"method":"POST","url":"https://h/","region":"r","service":"s","credentials":{"accessKeyId":"a"}}"#,
    )
    .unwrap();
    assert_eq!(
        request_from_json(&missing_secret),
        Decoded::Error(SignError::MissingCredentials)
    );
}

#[test]
fn sign_error_messages_match_corpus() {
    assert_eq!(
        SignError::MissingCredentials.message(),
        "AWS SigV4 requires both accessKeyId and secretAccessKey"
    );
    assert_eq!(SignError::InvalidUrl.message(), "Invalid URL");
}

#[test]
fn signed_time_and_body_decode() {
    let req: Value = serde_json::from_str(
        r#"{"method":"POST","url":"https://h/p","region":"r","service":"s","credentials":{"accessKeyId":"a","secretAccessKey":"b"},"body":{"$bytes":[65,66]},"date":{"$date":"2015-08-30T12:36:00.000Z"}}"#,
    )
    .unwrap();
    let Decoded::Value(decoded) = request_from_json(&req) else {
        panic!("decodes");
    };
    assert_eq!(decoded.body, Body::RawBytes(vec![65, 66]));
    assert_eq!(
        decoded.date,
        SigningTime::Utc(
            chrono::DateTime::parse_from_rfc3339("2015-08-30T12:36:00.000Z")
                .unwrap()
                .with_timezone(&chrono::Utc)
        )
    );
}

#[test]
fn sign_request_is_reusable_by_value() {
    let req = request_from_json(&serde_json::json!({
        "method": "POST",
        "url": "https://h/p",
        "region": "r",
        "service": "s",
        "credentials": {"accessKeyId": "a", "secretAccessKey": "b"},
        "date": {"$date": "2015-08-30T12:36:00.000Z"}
    }));
    let Decoded::Value(req) = req else {
        panic!("decodes");
    };
    assert_eq!(
        sign_aws_request(&req).unwrap(),
        sign_aws_request(&req).unwrap()
    );
}
