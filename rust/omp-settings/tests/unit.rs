//! Expectations derived from `route.js:47` and `route.js:53-64`.

use omp_settings::{build_omp_provider_yaml, has_9_router_in_yml};

#[test]
fn detect_and_build_yaml() {
    assert!(has_9_router_in_yml("  9router:
    baseUrl: x".into()));
    assert!(has_9_router_in_yml("baseUrl: http://localhost:20128/v1".into()));
    assert!(!has_9_router_in_yml("provider: openai".into()));
    assert!(!has_9_router_in_yml(String::new()));

    let yaml = build_omp_provider_yaml("http://localhost:20128".into(), "secret".into());
    assert!(yaml.contains("baseUrl: http://localhost:20128/v1"), "yaml={yaml}");
    assert!(yaml.contains("apiKey: secret"), "yaml={yaml}");
    // Already-/v1 input is not doubled.
    let yaml2 = build_omp_provider_yaml("http://localhost:20128/v1".into(), String::new());
    assert!(yaml2.contains("baseUrl: http://localhost:20128/v1
"), "yaml={yaml2}");
}
