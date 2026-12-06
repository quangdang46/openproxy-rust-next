//! Expectations from `install.js:11,21,33`.
//! SHA1("") = da39a3ee…; SHA1("abc") = a9993e36… (FIPS vectors).

use mitm_cert::{cert_fingerprint_from_pem, linux_cert_config};
use serde_json::json;

#[test]
fn linux_config_selection() {
    assert_eq!(
        linux_cert_config(&[]),
        json!({"dir": "/usr/local/share/ca-certificates", "cmd": "update-ca-certificates"})
    );
    assert_eq!(
        linux_cert_config(&["/etc/pki/trust/anchors", "/etc/ca-certificates/trust-source/anchors"]),
        json!({"dir": "/etc/ca-certificates/trust-source/anchors", "cmd": "update-ca-trust"})
    );
}

#[test]
fn fingerprint_empty_der() {
    assert_eq!(
        cert_fingerprint_from_pem("-----BEGIN CERTIFICATE-----\n\n-----END CERTIFICATE-----"),
        "DA:39:A3:EE:5E:6B:4B:0D:32:55:BF:EF:95:60:18:90:AF:D8:07:09"
    );
}

#[test]
fn fingerprint_abc_der() {
    // base64("abc") = "YWJj"
    assert_eq!(
        cert_fingerprint_from_pem("-----BEGIN CERTIFICATE-----\nYWJj\n-----END CERTIFICATE-----"),
        "A9:99:3E:36:47:06:81:6A:BA:3E:25:71:78:50:C2:6C:9C:D0:D8:9D"
    );
}
