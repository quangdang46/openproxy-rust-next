use api_v1_responses::cors_headers;
use serde_json::json;

#[test]
fn cors_headers_pinned() {
    assert_eq!(cors_headers(), json!({
        "Access-Control-Allow-Origin": "*",
        "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
        "Access-Control-Allow-Headers": "*",
    }));
}
