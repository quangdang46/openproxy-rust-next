use cli_terminal_ui::{placeholder_header, render_header};
use serde_json::json;

#[test]
fn header_off_and_placeholder() {
    let h = render_header(20128, &json!([]), &json!({}));
    assert!(h.contains("Endpoint: http://localhost:20128/v1"), "{h}");
    assert!(h.contains("No API keys yet"));
    assert_eq!(placeholder_header(20128).lines().count(), 3);
    assert!(placeholder_header(1).contains("http://localhost:1/v1"));
}

#[test]
fn header_on_with_keys() {
    let h = render_header(20128,
        &json!([{"key": "sk-a"}, {"key": "sk-b"}]),
        &json!({"enabled": true, "publicUrl": "https://t.example", "shortId": "ab12"}));
    assert!(h.contains("https://t.example/v1"), "{h}");
    assert!(h.contains("ON"));
    assert!(h.contains("(ab12)"));
    assert!(h.contains("sk-a") && h.contains("sk-b"));
    // strict === true: enabled truthy-non-bool stays OFF
    let h2 = render_header(20128, &json!([]), &json!({"enabled": 1, "publicUrl": "https://t.example"}));
    assert!(h2.contains("OFF"));
}
