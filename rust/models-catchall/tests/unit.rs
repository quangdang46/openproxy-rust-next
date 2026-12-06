//! Expectations from `route.js:5-12,44-51,60-69`.

use models_catchall::{join_identifier, kind_filter, model_not_found_body, models_list_body};
use serde_json::json;

#[test]
fn routing_and_bodies() {
    assert_eq!(join_identifier(&json!(["a", "b"])), "a/b");
    assert_eq!(join_identifier(&json!("web")), "web");
    assert_eq!(join_identifier(&json!(["", "x"])), "x");
    assert_eq!(
        kind_filter(&json!(["web"]), "web"),
        Some(vec!["webSearch".to_string(), "webFetch".to_string()])
    );
    assert_eq!(kind_filter(&json!("image-to-text"), "image-to-text"), Some(vec!["imageToText".to_string()]));
    assert_eq!(kind_filter(&json!(["a", "b"]), "a/b"), None);
    assert_eq!(kind_filter(&json!(["llm"]), "llm"), None);
    assert_eq!(models_list_body(&[json!({"id": "m"})]), json!({"object": "list", "data": [{"id": "m"}]}));
    assert_eq!(
        model_not_found_body("x/y"),
        json!({"error": {"message": "The model 'x/y' does not exist or you do not have access to it.", "type": "invalid_request_error", "code": "model_not_found"}})
    );
}
