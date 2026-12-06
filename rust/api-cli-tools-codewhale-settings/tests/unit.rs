//! Expectations from the JS route (`route.js:33`, `:97`).

use api_cli_tools_codewhale_settings::{has_9_router_config, normalize_base_url_v1};

#[test]
fn has_9router_config_detection() {
    assert!(!has_9_router_config(""));
    assert!(has_9_router_config("# config - managed by 9Router"));
    assert!(has_9_router_config("base_url = \"http://localhost:20128/v1\""));
    assert!(!has_9_router_config("base_url = \"https://api.openai.com/v1\""));
}

#[test]
fn normalize_v1_suffix() {
    assert_eq!(normalize_base_url_v1("http://localhost:20128"), "http://localhost:20128/v1");
    assert_eq!(normalize_base_url_v1("http://localhost:20128/v1"), "http://localhost:20128/v1");
}
