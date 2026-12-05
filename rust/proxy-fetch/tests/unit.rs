//! Typed unit tests for `is_stale_socket_error`.

use proxy_fetch::{is_stale_socket_error, SocketError};
use serde_json::{json, Value};

fn s(v: &str) -> Value {
    Value::String(v.to_string())
}

fn err(code: Option<&str>, message: Option<&str>) -> SocketError {
    SocketError {
        name: None,
        message: message.map(|m| s(m)),
        code: code.map(|c| s(c)),
        cause: None,
    }
}

#[test]
fn stale_codes_are_true() {
    for code in ["UND_ERR_SOCKET", "ECONNRESET", "EPIPE", "UND_ERR_HEADERS_TIMEOUT"] {
        assert!(is_stale_socket_error(Some(&err(Some(code), None))), "{code}");
    }
}

#[test]
fn non_stale_codes_and_tls_are_false() {
    for code in [
        "ENOTFOUND",
        "EAI_AGAIN",
        "ECONNREFUSED",
        "EHOSTUNREACH",
        "ENETUNREACH",
        "UND_ERR_CONNECT_TIMEOUT",
        "UND_ERR_INVALID_ARG",
        "SELF_SIGNED_CERT_IN_CHAIN",
        "CERT_HAS_EXPIRED",
        "ERR_TLS_CERT_ALTNAME_INVALID",
    ] {
        assert!(!is_stale_socket_error(Some(&err(Some(code), None))), "{code}");
    }
}

#[test]
fn abort_error_name_is_false() {
    let e = SocketError {
        name: Some(s("AbortError")),
        ..err(Some("ECONNRESET"), None)
    };
    assert!(!is_stale_socket_error(Some(&e)));
}

#[test]
fn message_substrings_match_case_insensitively() {
    assert!(is_stale_socket_error(Some(&err(None, Some("socket hang up")))));
    assert!(is_stale_socket_error(Some(&err(
        None,
        Some("read ECONNRESET: other side closed")
    ))));
    assert!(!is_stale_socket_error(Some(&err(None, Some("fetch failed")))));
    // Case-insensitive: "SOCKET HANG UP!" lowercases to contain the substring.
    assert!(is_stale_socket_error(Some(&err(None, Some("SOCKET HANG UP!")))));
}

#[test]
fn cause_code_shadows_own_code() {
    // `cause.code || code` — first truthy wins.
    let mut e = err(Some("ENOTFOUND"), None);
    e.cause = Some(Box::new(err(Some("EPIPE"), None)));
    assert!(is_stale_socket_error(Some(&e)));

    // TLS cert in cause wins over a stale own code → false.
    let mut e = err(Some("ECONNRESET"), None);
    e.cause = Some(Box::new(err(Some("CERT_HAS_EXPIRED"), None)));
    assert!(!is_stale_socket_error(Some(&e)));
}

#[test]
fn cause_message_contributes_to_haystack() {
    let mut e = err(None, None);
    e.cause = Some(Box::new(err(None, Some("the other side closed"))));
    assert!(is_stale_socket_error(Some(&e)));
}

#[test]
fn non_object_inputs_are_false() {
    assert!(!is_stale_socket_error(None));
    assert!(!is_stale_socket_error(Some(&SocketError::default())));
}

#[test]
fn non_string_code_never_matches_but_still_shadows() {
    // cause.code = 5 (truthy non-string): shadows own "ECONNRESET", and
    // itself never matches → falls through to message check → false.
    let mut e = err(Some("ECONNRESET"), Some("harmless"));
    e.cause = Some(Box::new(SocketError {
        name: None,
        message: None,
        code: Some(json!(5)),
        cause: None,
    }));
    assert!(!is_stale_socket_error(Some(&e)));
}

#[test]
fn non_string_message_is_stringified() {
    // `${5}` → "5" — no substring match → false; bool/null likewise.
    let e = SocketError {
        name: None,
        message: Some(json!(true)),
        code: None,
        cause: None,
    };
    assert!(!is_stale_socket_error(Some(&e)));
}
