//! Domain unit tests for the typed kiro-external-idp API.

use kiroexternalidp_rs::{
    ScopeInput, decode_jwt_payload, normalize_kiro_external_idp_auth, normalize_scope,
    normalize_scope_values, validate_microsoft_token_endpoint,
};
use serde_json::{Value, json};

#[test]
fn token_endpoint_validation() {
    assert_eq!(
        validate_microsoft_token_endpoint(Some(
            "https://login.microsoftonline.com/common/oauth2/v2.0/token"
        ))
        .unwrap(),
        "https://login.microsoftonline.com/common/oauth2/v2.0/token"
    );
    assert_eq!(
        validate_microsoft_token_endpoint(None).unwrap_err(),
        "token_endpoint is required"
    );
    assert_eq!(
        validate_microsoft_token_endpoint(Some("   ")).unwrap_err(),
        "token_endpoint is required"
    );
    assert_eq!(
        validate_microsoft_token_endpoint(Some("not a url")).unwrap_err(),
        "token_endpoint must be a valid URL"
    );
    assert_eq!(
        validate_microsoft_token_endpoint(Some("http://login.microsoftonline.com/x"))
            .unwrap_err(),
        "token_endpoint must use https"
    );
    assert_eq!(
        validate_microsoft_token_endpoint(Some("https://evil.example.com/x")).unwrap_err(),
        "token_endpoint must be a Microsoft login endpoint"
    );
}

#[test]
fn scope_normalization() {
    assert_eq!(normalize_scope(ScopeInput::Single("  a b  ")), "a b");
    assert_eq!(
        normalize_scope(ScopeInput::Multiple(&[" a ", "", "b", "  "])),
        "a b"
    );
    // Non-string array elements coerce to "" and drop.
    assert_eq!(
        normalize_scope_values(&[json!("x"), json!(5), json!("y")]),
        "x y"
    );
    assert_eq!(normalize_scope(ScopeInput::Single("")), "");
}

#[test]
fn jwt_payload_decode() {
    // {"sub":"u1","exp":999} base64url.
    let jwt = "h.eyJzdWIiOiJ1MSIsImV4cCI6OTk5fQ.s";
    let p = decode_jwt_payload(Some(jwt)).unwrap();
    assert_eq!(p["sub"], "u1");
    assert_eq!(decode_jwt_payload(Some("not-a-jwt")), None);
    assert_eq!(decode_jwt_payload(Some("")), None);
    assert_eq!(decode_jwt_payload(None), None);
}

fn valid_auth() -> Value {
    json!({
        "access_token": "at",
        "refresh_token": "rt",
        "client_id": "cid",
        "token_endpoint": "https://login.microsoftonline.com/common/oauth2/v2.0/token",
        "profile_arn": "arn:aws:codewhisperer:us-east-1:1:profile/DEV",
        "scopes": ["a", "b"],
        "expires_at": "2030-01-01T00:00:00.000Z"
    })
}

#[test]
fn normalize_auth_happy_path() {
    let auth = normalize_kiro_external_idp_auth(&valid_auth()).unwrap();
    assert_eq!(auth.access_token, "at");
    assert_eq!(auth.refresh_token, "rt");
    assert_eq!(auth.expires_at, "2030-01-01T00:00:00.000Z");
    assert_eq!(auth.email, None);
    assert_eq!(auth.provider_specific_data.profile_arn, "arn:aws:codewhisperer:us-east-1:1:profile/DEV");
    assert_eq!(auth.provider_specific_data.region, "us-east-1");
    assert_eq!(auth.provider_specific_data.scope, "a b");
    let v = auth.to_value();
    assert_eq!(v["providerSpecificData"]["authMethod"], "external_idp");
    assert_eq!(v["providerSpecificData"]["provider"], "CLIProxyAPI");
    assert_eq!(v["email"], Value::Null);
}

#[test]
fn normalize_auth_errors_and_aliases() {
    assert_eq!(
        normalize_kiro_external_idp_auth(&json!("not json")).unwrap_err(),
        "CLIProxyAPI auth JSON is invalid"
    );
    assert_eq!(
        normalize_kiro_external_idp_auth(&json!(5)).unwrap_err(),
        "CLIProxyAPI auth JSON is required"
    );
    assert_eq!(
        normalize_kiro_external_idp_auth(&json!({})).unwrap_err(),
        "token_endpoint is required"
    );

    // camelCase aliases.
    let a = json!({
        "accessToken": "at2",
        "refreshToken": "rt2",
        "clientId": "cid2",
        "tokenEndpoint": "https://login.microsoftonline.com/t",
        "profileArn": "arn2",
        "scope": "s1 s2",
        "expiresAt": "2030-01-01T00:00:00.000Z"
    });
    let auth = normalize_kiro_external_idp_auth(&a).unwrap();
    assert_eq!(auth.access_token, "at2");
    assert_eq!(auth.provider_specific_data.scope, "s1 s2");
    let mut a = a;
    a["auth_method"] = json!("other");
    assert_eq!(
        normalize_kiro_external_idp_auth(&a).unwrap_err(),
        "Only external_idp Kiro auth is supported by this importer"
    );
}

#[test]
fn normalize_auth_required_fields() {
    for (key, err) in [
        ("access_token", "access_token is required"),
        ("refresh_token", "refresh_token is required"),
        ("client_id", "client_id is required"),
        ("profile_arn", "profile_arn is required"),
    ] {
        let mut a = valid_auth();
        a.as_object_mut().unwrap().remove(key);
        assert_eq!(normalize_kiro_external_idp_auth(&a).unwrap_err(), err, "{key}");
    }
    let mut a = valid_auth();
    a["scopes"] = json!([]);
    assert_eq!(
        normalize_kiro_external_idp_auth(&a).unwrap_err(),
        "scopes is required"
    );
}

#[test]
fn email_falls_back_to_jwt_claims() {
    // JWT payload {"email":"jwt@x"} — header.payload.sig with payload
    // base64url of {"email":"jwt@x"}.
    let payload = "eyJlbWFpbCI6Imp3dEB4In0"; // {"email":"jwt@x"}
    let mut a = valid_auth();
    a["access_token"] = json!(format!("h.{payload}.s"));
    let auth = normalize_kiro_external_idp_auth(&a).unwrap();
    assert_eq!(auth.email, Some(json!("jwt@x")));

    // input.email wins over the JWT claim.
    a["email"] = json!("direct@x");
    let auth = normalize_kiro_external_idp_auth(&a).unwrap();
    assert_eq!(auth.email, Some(json!("direct@x")));
}
