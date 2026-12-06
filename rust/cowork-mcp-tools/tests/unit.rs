use cowork_mcp_tools::{auth_body, base_headers, error_body, extract_sse_result, init_error_body, initialize_payload, initialized_payload, is_auth_status, map_tools, tools_list_payload, PROTOCOL_VERSION, TIMEOUT_MS};
use serde_json::json;

#[test]
fn payloads() {
    assert_eq!(TIMEOUT_MS, 8000);
    assert_eq!(PROTOCOL_VERSION, "2025-06-18");
    assert_eq!(base_headers()["MCP-Protocol-Version"], "2025-06-18");
    assert_eq!(initialize_payload()["params"]["clientInfo"]["name"], "9router");
    assert_eq!(initialized_payload()["method"], "notifications/initialized");
    assert_eq!(tools_list_payload(), json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}));
}

#[test]
fn verdicts_and_extraction() {
    assert!(is_auth_status(401) && is_auth_status(403) && !is_auth_status(200));
    assert_eq!(auth_body(), json!({"requiresAuth": true, "tools": []}));
    assert_eq!(init_error_body(500), json!({"error": "init 500", "tools": []}));
    let sse = "event: message\ndata: {\"id\":1,\"result\":{}}\ndata: {\"id\":2,\"result\":{\"tools\":[{\"name\":\"t\",\"description\":\"d\"}]}}\n\n";
    assert!(extract_sse_result(sse).is_some());
    assert!(extract_sse_result("data: {\"id\":\"2\",\"result\":{}}\n").is_none());
    assert_eq!(map_tools(&json!({"result": {"tools": [{"name": "t"}, {"name": "u", "description": "dd"}]}})),
        json!({"tools": [{"name": "t", "description": ""}, {"name": "u", "description": "dd"}]}));
    assert_eq!(error_body(Some("AbortError"), Some("x")), json!({"error": "timeout", "tools": []}));
    assert_eq!(error_body(Some("TypeError"), Some("bad")), json!({"error": "bad", "tools": []}));
}
