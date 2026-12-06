use responses_compact::{cors_headers, flag_compact};
use serde_json::json;

#[test]
fn flag() {
    assert_eq!(flag_compact(&json!({"model": "m"})), json!({"model": "m", "_compact": true}));
    assert_eq!(flag_compact(&json!([1])), json!([1]));
    assert_eq!(flag_compact(&json!("s")), json!("s"));
}

#[test]
fn cors() {
    assert_eq!(cors_headers()["Access-Control-Allow-Methods"], "GET, POST, OPTIONS");
}
