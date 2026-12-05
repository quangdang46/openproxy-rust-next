//! Typed unit tests for `is_loopback_headroom_url`.

use headroom::{is_loopback_headroom_url, LOOPBACK_HOSTS};

#[test]
fn loopback_hosts_match() {
    for url in [
        "http://localhost:8787",
        "http://localhost:8787/",
        "http://localhost:8787/health",
        "http://LOCALHOST:8787",
        "http://127.0.0.1:8787",
        "http://127.1",
        "http://0x7f.1",
        "http://0177.0.0.1",
        "http://127.0.0.1.",
        "http://0.0.0.0:8787",
        "http://[::1]:8787",
        "http://user@localhost:1",
        "ftp://localhost:21",
    ] {
        assert!(is_loopback_headroom_url(url), "expected loopback: {url}");
    }
}

#[test]
fn non_loopback_and_invalid() {
    for url in [
        "https://example.com",
        "http://localhost.",
        "http://localhost%2f.evil.com",
        "http://localhost:99999",
        "http://::1:8787",
        "localhost:8787", // cannot-be-a-base: parses, no host
        "//localhost:8787", // scheme-relative: not absolute
        "x",
        "",
        "not a url",
    ] {
        assert!(!is_loopback_headroom_url(url), "expected non-loopback: {url}");
    }
}

#[test]
fn loopback_host_set_is_the_documented_five() {
    assert_eq!(LOOPBACK_HOSTS.len(), 5);
    for h in ["localhost", "127.0.0.1", "::1", "[::1]", "0.0.0.0"] {
        assert!(LOOPBACK_HOSTS.contains(&h));
    }
}
