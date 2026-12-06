//! Expectations from `src/app/api/health/route.js`.

use api_health::{cors_headers, health_body, options_status};
use serde_json::json;

#[test]
fn health_response_shape() {
    // route.js:10-14
    assert_eq!(health_body(), json!({"ok": true}));
    assert_eq!(options_status(), 204);
    let h = cors_headers();
    assert_eq!(h["Access-Control-Allow-Origin"], json!("*"));
    assert_eq!(h["Access-Control-Allow-Methods"], json!("GET, OPTIONS"));
}
