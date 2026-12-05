//! Hand-written tests for `sanitize_text` — the Bearer-token redaction
//! regex `/Bearer\s+[A-Za-z0-9._~+/=-]{8,}/gi`.

use cli_cmd_xaiVideo::sanitize_text;

#[test]
fn plain_text_passthrough() {
    assert_eq!(sanitize_text("hello world"), "hello world");
    assert_eq!(sanitize_text(""), "");
}

#[test]
fn bearer_token_redacted() {
    // 8+ token chars after "Bearer" + whitespace.
    assert_eq!(
        sanitize_text("Authorization: Bearer abcdefgh"),
        "Authorization: Bearer [redacted]"
    );
    // case-insensitive keyword; `=` is a token char so the whole run
    // after the whitespace is consumed.
    assert_eq!(
        sanitize_text("bearer token=XYZ_123+/="),
        "Bearer [redacted]"
    );
    // multiple occurrences; the replacement is always the canonical
    // "Bearer [redacted]" regardless of the matched keyword's case.
    assert_eq!(
        sanitize_text("Bearer aaaaaaaa and BEARER bbbbbbbb!"),
        "Bearer [redacted] and Bearer [redacted]!"
    );
    // token chars include . _ ~ + / = -
    assert_eq!(
        sanitize_text("x Bearer .~+/=-9z"),
        "x Bearer [redacted]"
    );
}

#[test]
fn short_or_missing_token_not_redacted() {
    // fewer than 8 token units -> no match.
    assert_eq!(sanitize_text("Bearer abc"), "Bearer abc");
    // no whitespace after keyword -> no match.
    assert_eq!(sanitize_text("Bearerabc"), "Bearerabc");
    // keyword alone.
    assert_eq!(sanitize_text("Bearer"), "Bearer");
    // token char boundary: space stops the run; a 7-char run is not redacted.
    assert_eq!(sanitize_text("Bearer abcdefg rest"), "Bearer abcdefg rest");
}
