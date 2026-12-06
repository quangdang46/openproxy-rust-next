//! Expectations from `route.js:8` (JS `new URL().port`).

use restart::parse_port_from_url;

#[test]
fn port_extraction() {
    assert_eq!(parse_port_from_url("http://127.0.0.1:20128"), Some(20128));
    assert_eq!(parse_port_from_url("http://host:65535"), Some(65535));
    assert_eq!(parse_port_from_url("http://host"), None);
    assert_eq!(parse_port_from_url("garbage"), None);
}
