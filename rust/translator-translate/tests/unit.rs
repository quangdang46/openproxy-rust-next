//! Expectations from `route.js:11,18,32,47,61,66`.

use serde_json::json;
use translator_translate::{first_active_connection, outer_precheck, project_credentials, step3_precheck, stream_flag, unwrap_body};

#[test]
fn prechecks_and_unwrap() {
    assert_eq!(outer_precheck(&json!({})).unwrap()["error"], json!("Step and body required"));
    assert_eq!(outer_precheck(&json!({"step": 2, "body": {}})), None);
    assert_eq!(unwrap_body(&json!({"body": {"a": 1}, "x": 2})), json!({"a": 1}));
    assert_eq!(unwrap_body(&json!({"x": 2})), json!({"x": 2}));
    assert_eq!(unwrap_body(&json!({"body": null, "x": 2})), json!({"body": null, "x": 2}));
    assert!(stream_flag(&json!({})));
    assert!(!stream_flag(&json!({"stream": false})));
    assert!(stream_flag(&json!({"stream": 0})));
    assert_eq!(step3_precheck(&json!({"provider": "p"})).unwrap()["error"], json!("provider and model required"));
    assert_eq!(step3_precheck(&json!({"provider": "p", "model": "m"})), None);
}

#[test]
fn active_connection_and_projection() {
    let conns = vec![json!({"id": "1", "isActive": false}), json!({"id": "2", "apiKey": "k"})];
    assert_eq!(first_active_connection(&conns).unwrap()["id"], json!("2"));
    let creds = project_credentials(&json!({"apiKey": "k", "projectId": "p1"}));
    assert_eq!(creds["apiKey"], json!("k"));
    assert_eq!(creds["projectId"], json!("p1"));
    assert_eq!(creds["accessToken"], json!(null));
}
