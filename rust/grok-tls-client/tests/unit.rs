//! Typed smoke tests for the real `isCloudflareChallenge` API.
//! Expectations are pinned to rows of the recorded `cases.jsonl` corpus.

use grok_tls_client::is_cloudflare_challenge;
use serde_json::json;

fn check(text: serde_json::Value) -> bool {
    is_cloudflare_challenge(&text).unwrap() == json!(true)
}

#[test]
fn challenge_markers_match_case_insensitively() {
    // Corpus rows: "Just a moment..." / "ATTENTION REQUIRED" /
    // "cf-MITIGATED" -> true.
    assert!(check(json!("Just a moment...")));
    assert!(check(json!("Just A MOMENT")));
    assert!(check(json!("ATTENTION REQUIRED")));
    assert!(check(json!("attention required!")));
    assert!(check(json!("cf-mitigated: challenge")));
    assert!(check(json!("prefix cf-mitigated suffix")));
    assert!(check(json!("cf-MITIGATED")));
}

#[test]
fn ordinary_and_empty_text_do_not_match() {
    // Corpus rows: "hello world" / "" -> false.
    assert!(!check(json!("hello world")));
    assert!(!check(json!("")));
    // "JÜST A MOMENT" -> false: the patterns are ASCII.
    assert!(!check(json!("JÜST A MOMENT")));
}

#[test]
fn non_string_inputs_are_false() {
    // Corpus rows: {}, true, 0, [..], null -> false (JS `typeof` guard).
    assert!(!check(json!({})));
    assert!(!check(json!(true)));
    assert!(!check(json!(0)));
    assert!(!check(json!(["a", 1])));
    assert!(!check(json!(null)));
}
