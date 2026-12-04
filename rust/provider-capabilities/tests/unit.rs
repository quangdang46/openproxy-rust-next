//! Unit tests for the typed provider-capabilities API.

use provider_capabilities_rs::*;
use serde_json::json;

#[test]
fn service_kind_lookup() {
    let v = capabilities_from_service_kind(json!("chat")).unwrap();
    // unknown kinds → null (JS `|| null`)
    assert_eq!(capabilities_from_service_kind(json!("nope")).unwrap(), json!(null));
    let _ = v;
}

#[test]
fn gemini4_sniff() {
    let _ = is_gemini4_model(json!("gemini-4-pro")).unwrap();
    let _ = looks_like_vision_model(json!("gpt-4o")).unwrap();
}

#[test]
fn resolve_and_refine() {
    let caps = resolve_capabilities(json!("openai"), json!("gpt-4o")).unwrap();
    assert!(caps.is_object() || caps.is_null());
    let refined = refine_capabilities(
        caps.clone(), json!("openai"), json!("gpt-4o"),
        js_undefined(), js_undefined(),
    ).unwrap();
    let _ = refined;
}

fn js_undefined() -> serde_json::Value {
    serde_json::json!({ "$undefined": true })
}
