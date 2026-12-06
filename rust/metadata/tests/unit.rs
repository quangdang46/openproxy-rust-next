//! Expectations from `src/app/api/auth/saml/metadata/route.js`.

use metadata::{error_body, error_headers, success_headers};
use serde_json::json;

#[test]
fn error_xml_shape() {
    // route.js:18: `<?xml version="1.0"?><Error>${error.message || "Failed to generate metadata"}</Error>`
    assert_eq!(error_body("boom"), "<?xml version=\"1.0\"?><Error>boom</Error>");
    assert_eq!(error_body(""), "<?xml version=\"1.0\"?><Error>Failed to generate metadata</Error>");
}

#[test]
fn headers() {
    // route.js:13-14 and 21
    assert_eq!(success_headers()["Content-Type"], json!("application/xml"));
    assert_eq!(success_headers()["Cache-Control"], json!("no-cache"));
    assert_eq!(error_headers()["Content-Type"], json!("application/xml"));
    assert!(error_headers().get("Cache-Control").is_none());
}
