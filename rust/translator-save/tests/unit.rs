//! Expectations from `route.js:8-20`.

use serde_json::json;
use translator_save::save_precheck;

#[test]
fn precheck_rules() {
    assert_eq!(save_precheck(&json!({"file": "1_req_client.json"})).unwrap()["error"], json!("File and content required"));
    assert_eq!(save_precheck(&json!({"content": "x"})).unwrap()["error"], json!("File and content required"));
    assert_eq!(save_precheck(&json!({"file": "evil", "content": "x"})).unwrap()["error"], json!("Invalid file name"));
    // Empty-string content is writable in JS (only undefined fails).
    assert_eq!(save_precheck(&json!({"file": "5_res_provider.txt", "content": ""})), None);
    assert_eq!(save_precheck(&json!({"file": "5_res_provider.txt", "content": null})), None);
}
