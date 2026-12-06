//! Expectations from `route.js:37-99`.

use provider_nodes::normalize_node_input;
use serde_json::json;

#[test]
fn validation_and_shaping() {
    assert_eq!(
        normalize_node_input(&json!({"prefix": "p"}), "g1"),
        json!({"error": "Name is required", "status": 400})
    );
    assert_eq!(
        normalize_node_input(&json!({"name": "  ", "prefix": "p"}), "g1"),
        json!({"error": "Name is required", "status": 400})
    );
    assert_eq!(
        normalize_node_input(&json!({"name": "n"}), "g1"),
        json!({"error": "Prefix is required", "status": 400})
    );
    // default type openai-compatible requires apiType chat/responses (:49)
    assert_eq!(
        normalize_node_input(&json!({"name": "n", "prefix": "p", "apiType": "embeddings"}), "g1"),
        json!({"error": "Invalid OpenAI compatible API type", "status": 400})
    );
    let out = normalize_node_input(
        &json!({"name": " N ", "prefix": " p ", "apiType": "chat", "baseUrl": "https://x/v1/"}),
        "g1",
    );
    // openai branch keeps trailing slash (:58, no replace)
    assert_eq!(out["node"]["id"], json!("openai-compatible-chat-g1"));
    assert_eq!(out["node"]["baseUrl"], json!("https://x/v1/"));
    assert_eq!(out["node"]["name"], json!("N"));
    assert_eq!(out["node"]["prefix"], json!("p"));
    // custom-embedding strips one trailing / then /embeddings (:66-69)
    let out = normalize_node_input(
        &json!({"name": "n", "prefix": "p", "type": "custom-embedding", "baseUrl": "https://x/v1/embeddings/"}),
        "g1",
    );
    assert_eq!(out["node"]["id"], json!("custom-embedding-g1"));
    assert_eq!(out["node"]["baseUrl"], json!("https://x/v1"));
    // anthropic-compatible strips /messages (:84-87); default baseUrl :13
    let out = normalize_node_input(
        &json!({"name": "n", "prefix": "p", "type": "anthropic-compatible", "baseUrl": "https://a/v1/messages"}),
        "g1",
    );
    assert_eq!(out["node"]["baseUrl"], json!("https://a/v1"));
    let out = normalize_node_input(&json!({"name": "n", "prefix": "p", "type": "anthropic-compatible"}), "g1");
    assert_eq!(out["node"]["baseUrl"], json!("https://api.anthropic.com/v1"));
    assert_eq!(
        normalize_node_input(&json!({"name": "n", "prefix": "p", "type": "bogus"}), "g1"),
        json!({"error": "Invalid provider node type", "status": 400})
    );
}
