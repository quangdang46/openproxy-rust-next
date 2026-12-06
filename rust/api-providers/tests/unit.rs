//! Expectations from `route.js:16,32`.

use api_providers::{normalize_proxy_config, normalize_proxy_pool_id, port};
use serde_json::json;

#[test]
fn proxy_config_normalisation() {
    assert_eq!(
        normalize_proxy_config(&json!(null)),
        json!({"connectionProxyEnabled": false, "connectionProxyUrl": "", "connectionNoProxy": ""})
    );
    let on = normalize_proxy_config(&json!({"connectionProxyEnabled": true, "connectionProxyUrl": " http://p:8080 "}));
    assert_eq!(on["connectionProxyUrl"], json!("http://p:8080"));
    let bad = normalize_proxy_config(&json!({"connectionProxyEnabled": true}));
    assert_eq!(bad["error"], json!("Connection proxy URL is required when connection proxy is enabled"));
    // Only strict `true` enables (JS `=== true`).
    let truthy = normalize_proxy_config(&json!({"connectionProxyEnabled": 1, "connectionNoProxy": "x"}));
    assert_eq!(truthy["connectionProxyEnabled"], json!(false));
    assert_eq!(truthy["connectionNoProxy"], json!("x"));
}

#[test]
fn pool_id_sentinels_and_trim() {
    assert_eq!(port::proxy_pool_sentinel(None), Some(json!(null)));
    assert_eq!(port::proxy_pool_sentinel(Some(&json!("__none__"))), Some(json!(null)));
    assert_eq!(normalize_proxy_pool_id(Some(&json!("  pool-1 "))), Some("pool-1".to_string()));
    assert_eq!(normalize_proxy_pool_id(Some(&json!("   "))), None);
    assert_eq!(normalize_proxy_pool_id(Some(&json!(42))), Some("42".to_string()));
    assert_eq!(normalize_proxy_pool_id(None), None);
}
