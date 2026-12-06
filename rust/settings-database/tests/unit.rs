//! Expectations from `route.js:7,10`.

use serde_json::json;
use settings_database::is_cli_request;

#[test]
fn cli_token_header_detection() {
    assert!(is_cli_request(&json!([["x-9r-cli-token", "tok"]])));
    assert!(is_cli_request(&json!([["X-9R-CLI-Token", "tok"]])));
    assert!(!is_cli_request(&json!([["x-9r-cli-token", ""]])));
    assert!(!is_cli_request(&json!([["x-9r-password", "tok"]])));
    assert!(!is_cli_request(&json!([])));
}
