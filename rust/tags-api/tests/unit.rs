//! Expectations from `src/app/api/tags/route.js`.

use serde_json::json;
use tags_api::{cors_headers, get_body, get_headers};

#[test]
fn cors_headers_match_route() {
    // route.js:3-7
    let h = cors_headers();
    assert_eq!(h["Access-Control-Allow-Origin"], json!("*"));
    assert_eq!(h["Access-Control-Allow-Methods"], json!("GET, OPTIONS"));
    assert_eq!(h["Access-Control-Allow-Headers"], json!("*"));
}

#[test]
fn get_body_is_stringified_models() {
    // route.js:14: JSON.stringify(ollamaModels)
    assert_eq!(get_body(&json!({"models": []})), "{\"models\":[]}");
    // route.js:15: Content-Type merged with CORS_HEADERS
    let h = get_headers();
    assert_eq!(h["Content-Type"], json!("application/json"));
    assert_eq!(h["Access-Control-Allow-Origin"], json!("*"));
}
