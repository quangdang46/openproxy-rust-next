//! Typed unit tests for Claude signature validation.

use claudesignature_rs::{
    MAX_CLAUDE_SIGNATURE_LEN, has_claude_signature_prefix as has_prefix,
    is_valid_claude_signature as is_valid,
};

// Vectors computed with standard base64 (python base64.b64encode):
//   "EqvN7w=="  decodes to bytes starting 0x12 — a valid E-form payload.
//   "Eas="     decodes to bytes starting 0x11 — wrong marker.
//   "RXF2Tjd3PT0=" is base64("EqvN7w==") — a valid R-form envelope.
//   "RVE9PQ==" is base64("EQ==") — outer ok ('E'), inner marker wrong.
const E_VALID: &str = "EqvN7w==";
const E_BAD_MARKER: &str = "Eas=";
const R_VALID: &str = "RXF2Tjd3PT0=";
const R_BAD_INNER: &str = "RVE9PQ==";

#[test]
fn prefix_detection() {
    assert!(has_prefix(E_VALID));
    assert!(has_prefix(R_VALID));
    assert!(has_prefix(E_BAD_MARKER)); // prefix only checks the first char
    assert!(!has_prefix("QUJD")); // 'Q' — not E/R
    assert!(!has_prefix(""));
    assert!(!has_prefix("   "));
}

#[test]
fn e_form_validation() {
    assert!(is_valid(E_VALID));
    assert!(!is_valid(E_BAD_MARKER)); // decodes but marker byte is 0x11
    // Lenient alphabet: '-'/'_' accepted like '+'/'/'.
    let url_alphabet = E_VALID.replace('+', "-").replace('/', "_");
    assert_eq!(is_valid(&url_alphabet), is_valid(E_VALID));
}

#[test]
fn r_form_validation() {
    assert!(is_valid(R_VALID));
    assert!(!is_valid(R_BAD_INNER)); // inner payload lacks the marker
    // R-form whose outer layer does not start with 'E' is invalid:
    // "Rrrr" decodes to bytes starting 0x46 ('F'), not 0x45 ('E').
    assert!(has_prefix("Rrrr"));
    assert!(!is_valid("Rrrr"));
}

#[test]
fn non_ersig_prefixes_are_invalid() {
    for s in ["", "x", "QUJD", "1234", "hello world"] {
        assert!(!is_valid(s), "input {s:?}");
        assert!(!has_prefix(s), "input {s:?}");
    }
}

#[test]
fn cache_prefix_is_stripped() {
    // Everything through the first '#' is discarded, then trimmed.
    assert!(is_valid(&format!("some-cache-key#{E_VALID}")));
    assert!(is_valid(&format!("  #{R_VALID}  ")));
    assert!(has_prefix(&format!("k#{E_VALID}")));
    // A '#' inside otherwise leaves the remainder to validate alone.
    assert!(!is_valid(&format!("#{E_BAD_MARKER}")));
    // '#' alone leaves an empty signature.
    assert!(!is_valid("#"));
    assert!(!has_prefix("#"));
}

#[test]
fn surrounding_whitespace_is_trimmed() {
    assert!(is_valid(&format!("  {E_VALID}\n\t ")));
    assert!(has_prefix(&format!("\t{R_VALID}  ")));
}

#[test]
fn lenient_base64_ignores_garbage() {
    // Non-alphabet chars are skipped; '=' terminates.
    assert!(is_valid("Eq vN 7w=="));
    assert!(is_valid("EqvN7w==AAAA")); // trailing junk after '=' is cut
}

#[test]
fn length_cap_is_enforced_for_validation_only() {
    // has_prefix has no length check; is_valid rejects >32MiB UTF-16 units.
    let huge = format!("E{}", "A".repeat(MAX_CLAUDE_SIGNATURE_LEN));
    assert!(has_prefix(&huge));
    assert!(!is_valid(&huge));
}
