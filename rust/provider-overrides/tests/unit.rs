//! Expectations from `route.js:28-59` (constants :9-22).

use provider_overrides::normalize_override;
use serde_json::json;

#[test]
fn normalize_override_rules() {
    assert_eq!(normalize_override(&json!({})), json!({"override": null}));
    assert_eq!(normalize_override(&json!({"headers": null})), json!({"override": null}));
    assert_eq!(
        normalize_override(&json!({"headers": []})),
        json!({"error": "headers must be an object"})
    );
    assert_eq!(
        normalize_override(&json!({"headers": "x"})),
        json!({"error": "headers must be an object"})
    );
    // "" and null values filtered out before counting (:35)
    assert_eq!(
        normalize_override(&json!({"headers": {"x-a": "", "x-b": null}})),
        json!({"override": null})
    );
    assert_eq!(
        normalize_override(&json!({"headers": {"X-Custom": "v"}})),
        json!({"override": {"headers": {"X-Custom": "v"}}})
    );
    assert_eq!(
        normalize_override(&json!({"headers": {"bad name": "v"}})),
        json!({"error": "Invalid header name: bad name"})
    );
    assert_eq!(
        normalize_override(&json!({"headers": {"x-a": 3}})),
        json!({"error": "Invalid value for header x-a"})
    );
    assert_eq!(
        normalize_override(&json!({"headers": {"x-a": "v\n"}})),
        json!({"error": "Invalid value for header x-a"})
    );
    assert_eq!(
        normalize_override(&json!({"headers": {"Authorization": "v"}})),
        json!({"error": "Header Authorization cannot be overridden"})
    );
    let long = "a".repeat(8193);
    assert_eq!(
        normalize_override(&json!({"headers": {"x-a": long}})),
        json!({"error": "Header x-a value too long (max 8192)"})
    );
    let many: serde_json::Map<String, serde_json::Value> = (0..21)
        .map(|i| (format!("x-{i}"), json!("v")))
        .collect();
    assert_eq!(
        normalize_override(&json!({"headers": many})),
        json!({"error": "Too many headers (max 20)"})
    );
}
