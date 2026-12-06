//! Expectations from `route.js:15-52,54`.

use kiro_oauth_import::{build_connection_payload, resolve_idc_branch, validate_import_input};
use serde_json::json;

#[test]
fn branch_and_payload() {
    assert_eq!(
        validate_import_input(&json!({})).unwrap_err(),
        json!({"error": "Refresh token is required", "status": 400})
    );
    assert_eq!(validate_import_input(&json!({"refreshToken": ""})).unwrap(), "");

    let body = json!({"refreshToken": " rt "});
    let branch = resolve_idc_branch(&body);
    assert_eq!(branch["isIdc"], json!(false));
    assert_eq!(branch["authMethod"], json!("imported"));
    assert_eq!(branch["providerLabel"], json!("Imported"));

    let idc_body = json!({"refreshToken": "rt", "clientId": "cid", "clientSecret": "sec"});
    let idc = resolve_idc_branch(&idc_body);
    assert_eq!(idc["isIdc"], json!(true));
    assert_eq!(idc["refreshProviderSpecificData"]["region"], json!("us-east-1"));
    assert_eq!(idc["providerLabel"], json!("Enterprise"));

    // half-credentials are not IDC (:23)
    assert_eq!(resolve_idc_branch(&json!({"clientId": "c"}))["isIdc"], json!(false));

    let token_data = json!({"accessToken": "at"});
    let out = build_connection_payload(&body, &token_data, None, &branch, 0);
    assert_eq!(out["refreshToken"], json!("rt")); // trimmed fallback (:42)
    assert_eq!(out["expiresAtMs"], json!(3600 * 1000)); // default expiresIn (:43)
    assert_eq!(out["providerSpecificData"]["profileArn"], json!(null));
    assert_eq!(out["providerSpecificData"]["authMethod"], json!("imported"));

    let out2 = build_connection_payload(
        &idc_body,
        &json!({"accessToken": "at", "refreshToken": "new-rt", "expiresIn": 60, "profileArn": "arn2"}),
        Some(&json!("e@x")),
        &idc,
        1_000,
    );
    assert_eq!(out2["refreshToken"], json!("new-rt"));
    assert_eq!(out2["expiresAtMs"], json!(61_000));
    assert_eq!(out2["providerSpecificData"]["profileArn"], json!("arn2"));
    assert_eq!(out2["providerSpecificData"]["clientId"], json!("cid"));
}
