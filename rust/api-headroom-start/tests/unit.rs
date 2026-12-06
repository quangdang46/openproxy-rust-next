//! Expectations from `route.js:8` (JS `new URL().port`).

use api_headroom_start::parse_port_from_url;

#[test]
fn port_extraction() {
    assert_eq!(parse_port_from_url("http://127.0.0.1:8787"), Some(8787));
    assert_eq!(parse_port_from_url("http://localhost:8787/proxy?x=1"), Some(8787));
    assert_eq!(parse_port_from_url("http://user:pass@host:9000"), Some(9000));
    assert_eq!(parse_port_from_url("http://[::1]:8080"), Some(8080));
    assert_eq!(parse_port_from_url("http://host"), None);
    assert_eq!(parse_port_from_url("http://host:0"), None);
    assert_eq!(parse_port_from_url("not a url"), None);
}
