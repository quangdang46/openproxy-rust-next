use antigravity_mitm::{check_privilege, missing_field_body, normalize_router_base_url, patch_verdict, privilege_error_body, requires_sudo_password, resolve_password, status_body, DEFAULT_MITM_ROUTER_BASE};
use serde_json::json;

#[test]
fn normalize() {
    assert_eq!(normalize_router_base_url(None).unwrap(), DEFAULT_MITM_ROUTER_BASE);
    assert_eq!(normalize_router_base_url(Some("  ")).unwrap(), DEFAULT_MITM_ROUTER_BASE);
    assert_eq!(normalize_router_base_url(Some("http://x:20128///")).unwrap(), "http://x:20128");
    assert_eq!(normalize_router_base_url(Some("ftp://x")).unwrap_err(), "MITM router URL must use http or https");
    assert_eq!(normalize_router_base_url(Some("nope")).unwrap_err(), "Invalid MITM router URL");
}

#[test]
fn sudo_verdicts() {
    assert_eq!(resolve_password(Some("p"), Some("c")), Some("p"));
    assert_eq!(resolve_password(Some(""), Some("c")), Some("c"));
    assert_eq!(resolve_password(None, None), None);
    assert!(requires_sudo_password(false, None, true));
    assert!(!requires_sudo_password(true, None, true));
    assert!(!requires_sudo_password(false, Some("p"), true));
    assert!(check_privilege(true, false, true, None));
    assert!(!check_privilege(false, true, true, Some("p")));
    assert!(check_privilege(false, false, false, None));
    assert!(check_privilege(false, false, true, Some("p")));
    assert!(!check_privilege(false, false, true, None));
}

#[test]
fn bodies() {
    let b = status_body(true, Some(42), true, false, &json!({"claude": true}), true, false, false, true, Some(" http://h:1/ "));
    assert_eq!(b["mitmRouterBaseUrl"], "http://h:1/");
    assert_eq!(b["pid"], 42);
    assert_eq!(missing_field_body(false), (400, json!({"error": "Missing apiKey"})));
    assert_eq!(missing_field_body(true), (400, json!({"error": "Missing sudoPassword"})));
    assert_eq!(privilege_error_body(false, "start").1["error"], "Root or sudo password required to start MITM");
    assert_eq!(privilege_error_body(false, "disable").1["error"], "Root or sudo password required to modify DNS");
    assert_eq!(patch_verdict(None, Some("enable")).unwrap_err().0, 400);
    assert_eq!(patch_verdict(Some("c"), Some("bogus")).unwrap_err().1, json!({"error": "action must be enable, disable, or trust-cert"}));
    assert_eq!(patch_verdict(Some("c"), Some("enable")).unwrap(), "enable");
}
