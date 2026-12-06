//! Expectations from `route.js:13-68`.

use auth_status::{shape_auth_status, shape_auth_status_fallback};
use serde_json::json;

#[test]
fn password_user_defaults() {
    // route.js:13-15,28,38,41 with no session.
    let out = shape_auth_status(&json!({"password": "hash"}), None, false, false);
    assert_eq!(out["requireLogin"], json!(true));
    assert_eq!(out["authMode"], json!("password"));
    assert_eq!(out["ssoType"], json!("oidc"));
    assert_eq!(out["hasPassword"], json!(true));
    assert_eq!(out["authenticated"], json!(false));
    assert_eq!(out["displayName"], json!("Password user"));
    assert_eq!(out["loginMethod"], json!("Password"));
    assert_eq!(out["oidcName"], json!(null));
    assert_eq!(out["oidcLogin"], json!(false));
}

#[test]
fn display_name_priority_saml_then_oidc() {
    // route.js:21-26
    let s = json!({"saml": true, "samlName": " Sam ", "oidcName": "Ollie"});
    let out = shape_auth_status(&json!({}), Some(&s), false, true);
    assert_eq!(out["displayName"], json!("Sam"));
    assert_eq!(out["loginMethod"], json!("SAML"));
    assert_eq!(out["samlLogin"], json!(true));
    assert_eq!(out["samlConfigured"], json!(true));

    let s2 = json!({"oidc": true, "oidcEmail": " o@x.io "});
    let out2 = shape_auth_status(&json!({}), Some(&s2), true, false);
    assert_eq!(out2["displayName"], json!("o@x.io"));
    assert_eq!(out2["loginMethod"], json!("OIDC"));

    // Role labels when no name/email present (route.js:26).
    let s3 = json!({"oidc": true});
    assert_eq!(shape_auth_status(&json!({}), Some(&s3), true, false)["displayName"], json!("OIDC user"));
    let s4 = json!({"saml": true});
    assert_eq!(shape_auth_status(&json!({}), Some(&s4), false, true)["displayName"], json!("SAML user"));
}

#[test]
fn labels_trim_and_fallback() {
    // route.js:35,37
    let out = shape_auth_status(&json!({"oidcLoginLabel": "  ", "authMode": ""}), None, false, false);
    assert_eq!(out["oidcLoginLabel"], json!("Sign in with OIDC"));
    assert_eq!(out["samlLoginLabel"], json!("Sign in with SAML SSO"));
    assert_eq!(out["authMode"], json!("password")); // route.js:14 `|| "password"`
    let out2 = shape_auth_status(&json!({"oidcLoginLabel": "  SSO  "}), None, false, false);
    assert_eq!(out2["oidcLoginLabel"], json!("SSO"));
    // requireLogin only strict false disables (route.js:13).
    assert_eq!(shape_auth_status(&json!({"requireLogin": false}), None, false, false)["requireLogin"], json!(false));
    assert_eq!(shape_auth_status(&json!({"requireLogin": 0}), None, false, false)["requireLogin"], json!(true));
}

#[test]
fn catch_fallback_shape() {
    // route.js:50-68
    let out = shape_auth_status_fallback();
    assert_eq!(out["displayName"], json!("Password user"));
    assert_eq!(out["authenticated"], json!(false));
    assert_eq!(out["requireLogin"], json!(true));
    assert_eq!(out["oidcLoginLabel"], json!("Sign in with OIDC"));
}
