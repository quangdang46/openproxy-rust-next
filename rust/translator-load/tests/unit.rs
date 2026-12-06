//! Expectations from `route.js:8-22`.

use serde_json::json;
use translator_load::load_precheck;

#[test]
fn precheck_rules() {
    assert_eq!(load_precheck(None).unwrap()["error"], json!("File parameter required"));
    assert_eq!(load_precheck(Some("")).unwrap()["error"], json!("File parameter required"));
    assert_eq!(load_precheck(Some("../etc/passwd")).unwrap()["error"], json!("Invalid file name"));
    assert_eq!(load_precheck(Some("7_res_client.json")), None);
    assert_eq!(load_precheck(Some("1_req_client.json")), None);
}
