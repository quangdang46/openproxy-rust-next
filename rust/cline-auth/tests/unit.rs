//! Typed unit tests for the Cline auth helpers.

use clineauth_rs::{cline_access_token as access, cline_authorization_header as header};

#[test]
fn empty_and_blank_tokens_yield_empty() {
    for t in ["", "   ", "\t\n "] {
        assert_eq!(access(t), "", "input {t:?}");
        assert_eq!(header(t), "", "input {t:?}");
    }
}

#[test]
fn plain_token_is_trimmed() {
    assert_eq!(access("  tok_abc  "), "tok_abc");
    assert_eq!(header("  tok_abc  "), "Bearer tok_abc");
}

#[test]
fn workos_prefix_passes_through_with_original_case() {
    assert_eq!(access("workos:abc"), "workos:abc");
    // Case-insensitive detection, but the returned token keeps its casing.
    assert_eq!(access("WORKOS:AbC"), "WORKOS:AbC");
    assert_eq!(access("  WorkOs:x  "), "WorkOs:x");
}

#[test]
fn workos_jwt_gets_scheme_prefix() {
    // eyJ + base64url + '.' + base64url — a JWT header/payload pair.
    let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0In0";
    assert_eq!(access(jwt), format!("workos:{jwt}"));
    assert_eq!(header(jwt), format!("Bearer workos:{jwt}"));
    // Prefix match only — trailing junk is allowed, like the JS regex.
    assert!(access("eyJabc.def.extra").starts_with("workos:"));
}

#[test]
fn non_jwt_eyj_strings_are_not_prefixed() {
    // Missing the '.' + second segment → not a WorkOS JWT.
    assert_eq!(access("eyJhbGciOiJIUzI1NiJ9"), "eyJhbGciOiJIUzI1NiJ9");
    assert_eq!(access("eyJabc."), "eyJabc."); // second segment empty → no match
}

#[test]
fn header_wraps_normalized_token() {
    assert_eq!(header("workos:tok"), "Bearer workos:tok");
    assert_eq!(header("plain"), "Bearer plain");
}
