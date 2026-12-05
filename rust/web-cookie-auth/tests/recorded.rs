//! Replay the 484-case rust-anything corpus (`cases.jsonl`) through the
//! real typed API.
//!
//! Five cases encode non-JSON runtime values with wire markers (`$utf16`,
//! `$set`, `$bytes`, `$map`): the real API takes `&Value` and treats those
//! markers as ordinary objects, so they are skipped and counted. Every
//! other case — including the recorded V8 `TypeError` paths — is replayed
//! against the typed result or its matching [`Error`] message.

use std::fmt::Write as _;

use serde_json::Value;
use webcookieauth_rs::{
    Error, SessionIterable, build_grok_cookie_header, extract_cookie_value,
    normalize_cookie_header_input, normalize_session_cookie_header,
    normalize_session_cookie_headers, parse_json_cookies_to_header, strip_cookie_input_prefix,
    to_playwright_cookies,
};

const CASES: &str = include_str!("../cases.jsonl");

const MARKERS: &[&str] = &[
    "$undefined",
    "$num",
    "$bigint",
    "$date",
    "$utf16",
    "$map",
    "$set",
    "$bytes",
    "$buffer",
    "$aliasproto",
];

fn contains_marker(v: &Value) -> bool {
    match v {
        Value::Object(o) => {
            o.len() == 1
                && o.keys()
                    .next()
                    .is_some_and(|k| MARKERS.contains(&k.as_str()))
                || o.values().any(contains_marker)
        }
        Value::Array(a) => a.iter().any(contains_marker),
        _ => false,
    }
}

/// A case result: either a JS value or a recorded error message.
#[derive(Debug, PartialEq)]
enum Outcome {
    Value(Value),
    Error(String),
}

impl Outcome {
    fn from_case(case: &Value) -> Self {
        match (case.get("ok"), case.get("error")) {
            (Some(v), None) => Self::Value(v.clone()),
            (None, Some(e)) => Self::Error(e.as_str().expect("error is a string").to_string()),
            _ => panic!("case must have exactly one outcome: {case}"),
        }
    }

    fn from_result(result: Result<Value, Error>) -> Self {
        match result {
            Ok(v) => Self::Value(v),
            Err(e) => Self::Error(e.to_string()),
        }
    }
}

fn text(s: String) -> Value {
    Value::String(s)
}

fn replay(case: &Value) -> Outcome {
    let fn_name = case["fn"].as_str().expect("fn");
    let args = case["args"].as_array().expect("args");
    match fn_name {
        "stripCookieInputPrefix" => {
            Outcome::from_result(strip_cookie_input_prefix(&args[0]).map(&text))
        }
        "parseJsonCookiesToHeader" => {
            Outcome::from_result(parse_json_cookies_to_header(&args[0]).map(|r| match r {
                webcookieauth_rs::CookieJsonResult::NotJson => Value::Null,
                webcookieauth_rs::CookieJsonResult::Header(h) => Value::String(h),
            }))
        }
        "normalizeCookieHeaderInput" => {
            Outcome::from_result(normalize_cookie_header_input(&args[0]).map(&text))
        }
        "normalizeSessionCookieHeader" => {
            Outcome::from_result(normalize_session_cookie_header(&args[0], &args[1]).map(&text))
        }
        "toPlaywrightCookies" => Outcome::Value(Value::Array(
            to_playwright_cookies(&args[0], &args[1])
                .iter()
                .map(|c| c.to_value())
                .collect(),
        )),
        "extractCookieValue" => {
            Outcome::from_result(extract_cookie_value(&args[0], &args[1]).map(&text))
        }
        "buildGrokCookieHeader" => {
            Outcome::from_result(build_grok_cookie_header(&args[0]).map(&text))
        }
        "normalizeSessionCookieHeaders" => Outcome::from_result(
            SessionIterable::from_value(&args[0])
                .and_then(|iter| normalize_session_cookie_headers(&iter, &args[1]))
                .map(|v| Value::Array(v.into_iter().map(Value::String).collect())),
        ),
        other => panic!("unknown recorded function {other}"),
    }
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped_marker = 0usize;
    let mut mismatches = 0usize;
    let mut report = String::new();

    for line in CASES.lines() {
        if line.trim().is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        if case["args"]
            .as_array()
            .is_some_and(|a| a.iter().any(contains_marker))
        {
            skipped_marker += 1;
            continue;
        }
        replayed += 1;
        let expected = Outcome::from_case(&case);
        let actual = replay(&case);
        if actual != expected {
            mismatches += 1;
            let _ = writeln!(
                report,
                "MISMATCH {line}\n  expected={expected:?}\n  actual={actual:?}"
            );
        }
    }

    eprintln!(
        "total={total} replayed={replayed} skipped_marker={skipped_marker} mismatches={mismatches}"
    );
    assert!(report.is_empty(), "{report}");
    assert_eq!(mismatches, 0);
    assert_eq!(total, 484, "corpus size changed");
    assert_eq!(skipped_marker, 5, "marker skip count changed");
    assert_eq!(replayed, 479, "replay coverage regressed");
}
