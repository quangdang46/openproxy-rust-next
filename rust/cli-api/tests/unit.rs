use cli_api::{configure, default_config, has_body, is_https, network_error_body, parse_error_body, request_options, shape_response, timeout_body, token_input, CLI_TOKEN_HEADER, REQUEST_TIMEOUT_MS};
use serde_json::json;

#[test]
fn config_and_token() {
    assert_eq!(CLI_TOKEN_HEADER, "x-9r-cli-token");
    assert_eq!(REQUEST_TIMEOUT_MS, 30_000);
    assert_eq!(default_config(), json!({"host": "localhost", "port": 20128, "protocol": "http:"}));
    assert_eq!(configure(&default_config(), &json!({"port": 9999, "extra": 1})),
        json!({"host": "localhost", "port": 9999, "protocol": "http:", "extra": 1}));
    assert_eq!(token_input("mid", "sec"), "mid9r-cli-authsec");
    assert!(is_https("https:") && !is_https("http:"));
}

#[test]
fn request_shaping() {
    assert!(has_body("POST", Some(&json!({"a": 1}))));
    assert!(!has_body("GET", Some(&json!({"a": 1}))));
    assert!(!has_body("POST", None));
    assert!(!has_body("POST", Some(&json!(""))));
    let o = request_options(&default_config(), "GET", "/api/providers", "tok");
    assert_eq!(o["hostname"], "localhost");
    assert_eq!(o["headers"]["x-9r-cli-token"], "tok");
    assert_eq!(o["headers"]["Content-Type"], "application/json");
}

#[test]
fn response_shaping() {
    assert_eq!(shape_response(200, &json!({"ok": 1})), json!({"success": true, "data": {"ok": 1}, "statusCode": 200}));
    assert_eq!(shape_response(500, &json!({})), json!({"success": false, "error": "HTTP 500", "statusCode": 500}));
    assert_eq!(shape_response(200, &json!({"error": "bad"})), json!({"success": false, "error": "bad", "statusCode": 200}));
    // JS `||`: empty-string error falls back to HTTP text
    assert_eq!(shape_response(404, &json!({"error": ""}))["error"], "HTTP 404");
    assert_eq!(parse_error_body("Unexpected token"), json!({"success": false, "error": "Failed to parse response: Unexpected token"}));
    assert_eq!(network_error_body("ECONNREFUSED"), json!({"success": false, "error": "Network error: ECONNREFUSED"}));
    assert_eq!(timeout_body(), json!({"success": false, "error": "Request timeout"}));
}
