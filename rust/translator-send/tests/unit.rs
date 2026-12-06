//! Expectations from `route.js:7-34,38,44,49`.
//! 1700000000000 ms = 2023-11-14T22:13:20.000Z; +3600s = 23:13:20Z.

use serde_json::json;
use translator_send::{first_active_connection, project_credentials, refreshed_update_data, send_precheck};

#[test]
fn refresh_shaping() {
    let conn = json!({"id": "c1", "providerSpecificData": {"keep": 1}});
    let fresh = json!({"accessToken": "at", "expiresIn": 3600, "copilotToken": "ct"});
    let upd = refreshed_update_data(&conn, &fresh, 1700000000000);
    assert_eq!(upd["accessToken"], json!("at"));
    assert_eq!(upd["expiresAt"], json!("2023-11-14T23:13:20.000Z"));
    assert_eq!(upd["providerSpecificData"]["keep"], json!(1));
    assert_eq!(upd["providerSpecificData"]["copilotToken"], json!("ct"));
    // Falsy fields are dropped; explicit expiresAt passes through.
    let upd2 = refreshed_update_data(&conn, &json!({"accessToken": "", "expiresAt": "2027-01-01T00:00:00.000Z"}), 0);
    assert!(upd2.get("accessToken").is_none());
    assert_eq!(upd2["expiresAt"], json!("2027-01-01T00:00:00.000Z"));
}

#[test]
fn precheck_projection_active() {
    assert_eq!(send_precheck(&json!({"provider": "p"})).unwrap()["error"], json!("provider, model, and body required"));
    assert_eq!(send_precheck(&json!({"provider": "p", "model": "m", "body": {}})), None);
    let conns = vec![json!({"id": "0", "isActive": false}), json!({"id": "1"})];
    assert_eq!(first_active_connection(&conns).unwrap()["id"], json!("1"));
    let creds = project_credentials(&json!({"id": "c9", "apiKey": "k", "providerSpecificData": {"copilotToken": "ct", "copilotTokenExpiresAt": 5}}));
    assert_eq!(creds["connectionId"], json!("c9"));
    assert_eq!(creds["copilotToken"], json!("ct"));
    assert_eq!(creds["copilotTokenExpiresAt"], json!(5));
}
