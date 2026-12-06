//! Expectations from `route.js:32-100,110-115`.

use grok_cli_bulk_import::{bulk_results, normalize_accounts, shape_grok_account};
use serde_json::json;

#[test]
fn shaping() {
    assert_eq!(normalize_accounts(&json!({"accounts": [1]})).unwrap().len(), 1);
    assert_eq!(normalize_accounts(&json!(null)).unwrap_err(), "No accounts provided");

    assert_eq!(shape_grok_account(&json!([]), None, 0).unwrap_err(), "Item is not an object");
    assert_eq!(
        shape_grok_account(&json!({"x": 1}), None, 0).unwrap_err(),
        "Missing access_token / accessToken"
    );

    // snake_case wins (:61-63); expiresIn -> expiresAtMs (:79-81)
    let out = shape_grok_account(
        &json!({"access_token": "at", "accessToken": "ignored", "refresh_token": "rt", "expires_in": 120}),
        None,
        5_000,
    )
    .unwrap();
    assert_eq!(out["accessToken"], json!("at"));
    assert_eq!(out["refreshToken"], json!("rt"));
    assert_eq!(out["expiresAtMs"], json!(125_000));
    assert_eq!(out["providerSpecificData"]["authMethod"], json!("device_code"));
    assert_eq!(out["testStatus"], json!("active"));

    // email backfill from decoded JWT (:70-75); idToken rides in psd (:85)
    let out = shape_grok_account(
        &json!({"accessToken": "at", "id_token": "idt", "name": "Groks"}),
        Some(&json!("e@x")),
        0,
    )
    .unwrap();
    assert_eq!(out["email"], json!("e@x"));
    assert_eq!(out["providerSpecificData"]["idToken"], json!("idt"));
    assert_eq!(out["providerSpecificData"]["email"], json!("e@x"));
    assert_eq!(out["displayName"], json!("Groks"));
    assert_eq!(out["expiresAt"], json!(null));

    let out = bulk_results(2, &[Ok(json!({"id": "c1", "email": "e@x"})), Err("boom".into())]);
    assert_eq!(out["total"], json!(2));
    assert_eq!(out["success"], json!(1));
    assert_eq!(out["results"][0]["email"], json!("e@x"));
    assert_eq!(out["results"][1]["error"], json!("boom"));
}
