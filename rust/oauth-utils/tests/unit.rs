//! Typed unit tests for oauth-utils.

use oauth_utils::{
    generate_code_challenge, gray, info, print_key_value, print_list, print_section, success,
    warn, error,
};
use serde_json::json;

#[test]
fn pkce_challenge_known_vector() {
    // RFC 7636 appendix B verifier → known challenge.
    let v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
    let c = generate_code_challenge(&json!(v)).unwrap();
    assert_eq!(c, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    // Non-string data → Node-style error (message only, no prefix).
    let err = generate_code_challenge(&json!(null)).unwrap_err();
    assert!(err.contains("Received null"), "{err}");
    assert!(!err.starts_with("TypeError"));
}

#[test]
fn ui_printers_format() {
    assert_eq!(success(&json!("ok")), "\n✓ ok\n\n");
    assert_eq!(error(&json!("bad")), "\n✗ bad\n\n");
    assert_eq!(info(&json!("i")), "\ni\n\n");
    assert_eq!(warn(&json!("w")), "\n⚠ w\n\n");
    assert_eq!(gray(&json!("g")), "g\n");
    assert_eq!(print_section(&json!("S")), "\nS\n\n");
    assert_eq!(print_key_value(&json!("k"), &json!("v")), "  k: v\n");
    // ToString coercion.
    assert_eq!(print_key_value(&json!(1), &json!(null)), "  1: null\n");
}

#[test]
fn print_list_glyphs_and_errors() {
    let items = json!(["a", 1, null]);
    assert_eq!(
        print_list(&items, true).unwrap(),
        "  ✓ a\n  ✓ 1\n  ✓ null\n"
    );
    assert_eq!(
        print_list(&items, false).unwrap(),
        "  ✗ a\n  ✗ 1\n  ✗ null\n"
    );
    assert_eq!(
        print_list(&json!(null), true).unwrap_err(),
        "Cannot read properties of null (reading 'forEach')"
    );
    assert_eq!(
        print_list(&json!("x"), true).unwrap_err(),
        "items.forEach is not a function"
    );
}
