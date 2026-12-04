//! Replay the rust-anything recorded corpus (`cases.jsonl`, 484 cases
//! generated against the JS original) through the typed API.
//!
//! All eight exports are pure `Value`→`Value`; the port honors wire
//! markers natively, so args replay verbatim. Expected `ok` compares
//! as `serde_json::Value`; `error` strings are V8 messages which the
//! port emits verbatim (no class prefix added) — compared directly,
//! with a `TypeError: ` strip fallback just in case.

use serde_json::Value;
use webcookieauth_rs::{
    build_grok_cookie_header, extract_cookie_value, normalize_cookie_header_input,
    normalize_session_cookie_header, normalize_session_cookie_headers,
    parse_json_cookies_to_header, strip_cookie_input_prefix, to_playwright_cookies,
};

const CASES: &str = include_str!("../cases.jsonl");

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut mismatches = 0usize;

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case line is JSON");
        let f = case["fn"].as_str().expect("fn");
        let args = case["args"].as_array().expect("args array");

        replayed += 1;
        let result: Result<Value, String> = match f {
            "stripCookieInputPrefix" => strip_cookie_input_prefix(&args[0]),
            "parseJsonCookiesToHeader" => parse_json_cookies_to_header(&args[0]),
            "normalizeCookieHeaderInput" => normalize_cookie_header_input(&args[0]),
            "normalizeSessionCookieHeader" => {
                normalize_session_cookie_header(&args[0], &args[1])
            }
            "toPlaywrightCookies" => to_playwright_cookies(&args[0], &args[1]),
            "extractCookieValue" => extract_cookie_value(&args[0], &args[1]),
            "buildGrokCookieHeader" => build_grok_cookie_header(&args[0]),
            "normalizeSessionCookieHeaders" => {
                normalize_session_cookie_headers(&args[0], &args[1])
            }
            other => panic!("unknown fn {other}"),
        };

        match (case.get("error"), result) {
            (Some(expected), Err(e)) => {
                let want = expected.as_str().unwrap_or("");
                let got = e.strip_prefix("TypeError: ").unwrap_or(&e);
                if got != want && e != want {
                    mismatches += 1;
                    eprintln!("MISMATCH {f} args={args:?} error got={e:?} want={want:?}");
                }
            }
            (None, Ok(out)) => {
                if out != case["ok"] {
                    mismatches += 1;
                    eprintln!(
                        "MISMATCH {f} args={args:?}\n  got  {}\n  want {}",
                        out, case["ok"]
                    );
                }
            }
            (Some(e), Ok(out)) => {
                mismatches += 1;
                eprintln!("MISMATCH {f} args={args:?} expected error {e}, got {out}");
            }
            (None, Err(e)) => {
                mismatches += 1;
                eprintln!("MISMATCH {f} args={args:?} expected ok, got error {e}");
            }
        }
    }

    eprintln!("total={total} replayed={replayed} mismatches={mismatches}");
    assert_eq!(mismatches, 0, "{mismatches} recorded cases diverged");
}
