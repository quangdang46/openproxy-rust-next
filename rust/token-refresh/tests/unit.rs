use serde_json::{Value, json};
use tokenrefresh_rs::{
    format_provider_credentials, get_refresh_lead_ms, is_unrecoverable_refresh_error,
    parse_vertex_sa_json,
};

#[test]
fn unrecoverable_error_detection() {
    // Falsy input returns itself, not false.
    assert_eq!(is_unrecoverable_refresh_error(&Value::Null), Value::Null);
    assert_eq!(
        is_unrecoverable_refresh_error(&Value::Bool(false)),
        Value::Bool(false)
    );
    assert_eq!(
        is_unrecoverable_refresh_error(&json!(0)),
        json!(0)
    );
    // Truthy non-object → false.
    assert_eq!(
        is_unrecoverable_refresh_error(&json!("nope")),
        Value::Bool(false)
    );
    // Object with matching error string.
    for e in [
        "unrecoverable_refresh_error",
        "refresh_token_reused",
        "invalid_request",
        "invalid_grant",
    ] {
        assert_eq!(
            is_unrecoverable_refresh_error(&json!({"error": e})),
            Value::Bool(true),
            "{e}"
        );
    }
    assert_eq!(
        is_unrecoverable_refresh_error(&json!({"error": "other"})),
        Value::Bool(false)
    );
    // Non-string error never matches.
    assert_eq!(
        is_unrecoverable_refresh_error(&json!({"error": 5})),
        Value::Bool(false)
    );
}

#[test]
fn refresh_lead_ms_table() {
    assert_eq!(get_refresh_lead_ms(&json!("claude")), json!(14400000));
    assert_eq!(get_refresh_lead_ms(&json!("codex")), json!(600000));
    assert_eq!(get_refresh_lead_ms(&json!("kimi")), json!(300000));
    // Legacy id falls through to kimi.
    assert_eq!(get_refresh_lead_ms(&json!("kimi-coding")), json!(300000));
    // Unknown → TOKEN_EXPIRY_BUFFER_MS.
    assert_eq!(get_refresh_lead_ms(&json!("nope")), json!(300000));
    // Non-string providers coerce via String() then miss the table.
    assert_eq!(get_refresh_lead_ms(&json!(5)), json!(300000));
    assert_eq!(get_refresh_lead_ms(&Value::Null), json!(300000));
}

#[test]
fn vertex_sa_json_shape_check() {
    let sa = json!({
        "type": "service_account",
        "client_email": "a@b.iam",
        "private_key": "KEY",
        "project_id": "p",
    });
    let text = sa.to_string();
    assert_eq!(
        parse_vertex_sa_json(&json!(text)).unwrap(),
        sa
    );
    // Non-string apiKey → null.
    assert_eq!(parse_vertex_sa_json(&json!(true)), None);
    // Invalid JSON → null.
    assert_eq!(parse_vertex_sa_json(&json!("not json")), None);
    // Wrong type / missing fields → null.
    assert_eq!(
        parse_vertex_sa_json(&json!(r#"{"type":"other"}"#)),
        None
    );
    assert_eq!(
        parse_vertex_sa_json(&json!(
            r#"{"type":"service_account","client_email":"e","private_key":"k"}"#
        )),
        None
    );
    // Parsed non-object → null.
    assert_eq!(parse_vertex_sa_json(&json!("5")), None);
}

#[test]
fn provider_credentials_shapes() {
    let creds = json!({"apiKey": "K", "accessToken": "T", "refreshToken": "R", "projectId": "P"});
    // gemini → apiKey/accessToken/projectId.
    assert_eq!(
        format_provider_credentials(&json!("gemini"), &creds).unwrap(),
        json!({"apiKey": "K", "accessToken": "T", "projectId": "P"})
    );
    // claude pair.
    assert_eq!(
        format_provider_credentials(&json!("claude"), &creds).unwrap(),
        json!({"apiKey": "K", "accessToken": "T"})
    );
    // antigravity → accessToken/refreshToken/projectId.
    assert_eq!(
        format_provider_credentials(&json!("antigravity"), &creds).unwrap(),
        json!({"accessToken": "T", "refreshToken": "R", "projectId": "P"})
    );
    // Unknown provider → null.
    assert_eq!(
        format_provider_credentials(&json!("nope"), &creds).unwrap(),
        Value::Null
    );
    // Missing fields → $undefined markers.
    let out = format_provider_credentials(&json!("gemini"), &json!({})).unwrap();
    assert_eq!(out["apiKey"], json!({"$undefined": true}));
    // Nullish credentials → TypeError message.
    assert_eq!(
        format_provider_credentials(&json!("gemini"), &Value::Null).unwrap_err(),
        "Cannot read properties of null (reading 'apiKey')"
    );
    assert_eq!(
        format_provider_credentials(
            &json!("antigravity"),
            &json!({"$undefined": true})
        )
        .unwrap_err(),
        "Cannot read properties of undefined (reading 'accessToken')"
    );
}
