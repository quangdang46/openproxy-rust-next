//! Hand-written tests for `sentinel_hash` — FNV-1a + avalanche over
//! UTF-16 code units.

use chatgpt_web_sentinel::sentinel_hash;

#[test]
fn known_vectors() {
    // Recorded corpus: "x" -> "2f5cf62c", "" -> "ab3e7c0b" (offset basis
    // through the avalanche).
    assert_eq!(sentinel_hash("x"), "2f5cf62c");
    assert_eq!(sentinel_hash(""), "ab3e7c0b");
}

#[test]
fn deterministic_and_sensitive() {
    assert_eq!(sentinel_hash("hello"), sentinel_hash("hello"));
    assert_ne!(sentinel_hash("hello"), sentinel_hash("hellp"));
    assert_ne!(sentinel_hash("abc"), sentinel_hash("abcd"));
}

#[test]
fn utf16_units() {
    // A lone-surrogate-producing input can't come from &str; astral
    // chars hash as surrogate pairs, matching JS charCodeAt.
    let a = sentinel_hash("😀");
    let b = sentinel_hash("😃");
    assert_ne!(a, b);
    assert_eq!(a.len(), 8);
}
