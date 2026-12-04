//! Domain unit tests for the typed `build_catalog` API.

use modelcatalog_rs::{build_catalog, CatalogEntry, InputModality};
use serde_json::{json, Value};

fn entry(provider: &str, model: &str) -> CatalogEntry {
    CatalogEntry {
        provider: provider.to_string(),
        model: Some(model.to_string()),
        context_length: None,
        current: None,
    }
}

#[test]
fn modalities_emit_local_and_upstream_keys() {
    let catalog = json!({
        "zai": {
            "models": {
                "zai-org/GLM-4.6V:free": {
                    "modalities": { "input": ["text", "image", "pdf"] }
                }
            }
        }
    });
    // "glm" aliases to upstream "zai".
    let entries = vec![entry("glm", "glm-4.6v")];
    let out = build_catalog(&catalog, &entries).unwrap();

    assert_eq!(
        out.modalities("glm:glm-4.6v"),
        Some(&[InputModality::Vision, InputModality::Pdf][..])
    );
    // The upstream id is emitted too when it is not one of the locals.
    assert_eq!(
        out.modalities("zai:glm-4.6v"),
        Some(&[InputModality::Vision, InputModality::Pdf][..])
    );
    let v = out.to_value();
    assert_eq!(
        v["models"]["glm:glm-4.6v"],
        json!({"vision": true, "pdf": true})
    );
}

#[test]
fn provider_alias_resolves_limit_deltas() {
    let catalog = json!({
        "anthropic": {
            "models": {
                "claude-opus-4-20250514": { "limit": { "context": 200000, "output": 41000 } }
            }
        }
    });
    let mut e = entry("claude", "claude-opus-4-20250514");
    e.current = Some(json!({"contextWindow": 100000, "maxOutput": 40000}));
    let out = build_catalog(&catalog, &[e]).unwrap();

    // context 200000 vs 100000 → delta; output 41000 vs 40000 is a 2.5%
    // difference → inside the 10% tolerance, no delta.
    let d = out.delta("claude", "claude-opus-4-20250514").unwrap();
    assert_eq!(d.context_window, Some(json!(200000)));
    assert_eq!(d.max_output, None);
    assert_eq!(
        d.to_value(),
        json!({"contextWindow": 200000})
    );
}

#[test]
fn tolerance_boundary_suppresses_small_deltas() {
    let catalog = json!({
        "p": { "models": { "m": { "limit": { "context": 105, "output": 105 } } } }
    });
    let mut e = entry("p", "m");
    e.current = Some(json!({"contextWindow": 100, "maxOutput": 100}));
    let out = build_catalog(&catalog, &[e]).unwrap();
    // |105-100|/100 = 0.05 <= 0.1 → no delta.
    assert!(out.providers.is_empty());
}

#[test]
fn declared_context_length_suppresses_context_delta_only() {
    let catalog = json!({
        "p": { "models": { "m": { "limit": { "context": 999999, "output": 999999 } } } }
    });
    let mut e = entry("p", "m");
    e.context_length = Some(json!(500000));
    e.current = Some(json!({"contextWindow": 1, "maxOutput": 1}));
    let out = build_catalog(&catalog, &[e]).unwrap();
    let d = out.delta("p", "m").unwrap();
    // context suppressed by contextLength; output still deltas.
    assert_eq!(d.context_window, None);
    assert_eq!(d.max_output, Some(json!(999999)));
}

#[test]
fn missing_current_reproduces_type_error_on_delta_path() {
    let catalog = json!({
        "p": { "models": { "m": { "limit": { "context": 500 } } } }
    });
    // current = undefined → JS `current.contextWindow` throws.
    let e = entry("p", "m");
    assert_eq!(
        build_catalog(&catalog, &[e]).unwrap_err(),
        "Cannot read properties of undefined"
    );
    // current = null → the null TypeError.
    let mut e2 = entry("p", "m");
    e2.current = Some(Value::Null);
    assert_eq!(
        build_catalog(&catalog, &[e2]).unwrap_err(),
        "Cannot read properties of null"
    );
}

#[test]
fn non_string_model_errors_only_when_provider_resolves() {
    let catalog = json!({ "p": { "models": {} } });
    let mut e = entry("p", "unused");
    e.model = None; // non-string/missing model
    assert_eq!(
        build_catalog(&catalog, &[e]).unwrap_err(),
        "modelId.includes is not a function"
    );
    // Unknown provider → skipped before the model check.
    let mut e2 = entry("nope", "x");
    e2.model = None;
    assert!(build_catalog(&catalog, &[e2]).unwrap().providers.is_empty());
}

#[test]
fn empty_inputs_produce_empty_catalog() {
    let out = build_catalog(&json!({}), &[]).unwrap();
    assert!(out.models.is_empty());
    assert!(out.providers.is_empty());
    assert_eq!(out.to_value(), json!({"models": {}, "providers": {}}));
}
