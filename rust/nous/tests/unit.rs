//! Typed unit tests for `open-sse/services/nous.js`.

use nous_rs::{
    create_nous_api_key_probe, get_nous_api_key_validation_error,
    is_nous_api_key_accepted, normalize_nous_free_models, normalize_nous_models,
};
use serde_json::{Value, json};

fn payload(items: Value) -> Value {
    json!({"data": items})
}

#[test]
fn normalize_basic() {
    let out = normalize_nous_models(&payload(json!([
        {"id": "  alpha  ", "name": "Alpha", "context_length": 128000,
         "top_provider": {"max_completion_tokens": 4096},
         "description": "desc"},
        {"id": "beta"},                                  // name → id
        {"id": "  "},                                    // blank → dropped
        {"id": 5},                                       // non-string → dropped
        {"id": "gamma", "name": ""},                     // falsy name → id
        {"id": "delta", "context_length": "200k"},       // non-numeric → no ctx
        {"id": "eps", "context_length": "0x10"},         // hex → 16 (positive int)
    ])));
    let got: Vec<Value> = out.iter().map(|m| m.to_value()).collect();
    assert_eq!(
        got,
        vec![
            json!({"id": "alpha", "name": "Alpha", "contextLength": 128000,
                   "maxOutputTokens": 4096, "description": "desc"}),
            json!({"id": "beta", "name": "beta"}),
            json!({"id": "gamma", "name": "gamma"}),
            json!({"id": "delta", "name": "delta"}),
            json!({"id": "eps", "name": "eps", "contextLength": 16}),
        ]
    );
}

#[test]
fn normalize_payload_shapes() {
    // Bare array payload.
    let out = normalize_nous_models(&json!([{"id": "x"}]));
    assert_eq!(out.len(), 1);
    // data/models/results precedence: first truthy wins even if non-array.
    let p = json!({"data": "not-array", "models": [{"id": "y"}]});
    assert!(normalize_nous_models(&p).is_empty());
    let p = json!({"data": [], "models": [{"id": "y"}]});
    // data is truthy? [] is truthy in JS! → wins → empty array → []
    assert!(normalize_nous_models(&p).is_empty());
    let p = json!({"models": [{"id": "y"}], "results": [{"id": "z"}]});
    assert_eq!(normalize_nous_models(&p)[0].id, "y");
    // Non-object payload → [].
    for v in [json!(null), json!(0), json!("x"), json!(true)] {
        assert!(normalize_nous_models(&v).is_empty(), "v={v}");
    }
}

#[test]
fn normalize_modalities_filter() {
    let p = payload(json!([
        {"id": "text-ok", "architecture": {"output_modalities": ["text"]}},
        {"id": "empty-arr", "architecture": {"output_modalities": []}},
        {"id": "no-arch"},
        {"id": "img-only", "architecture": {"output_modalities": ["image"]}},
        {"id": "mixed", "architecture": {"output_modalities": ["image", "text"]}},
        {"id": "nonarray", "architecture": {"output_modalities": "text"}},
    ]));
    let ids: Vec<String> = normalize_nous_models(&p)
        .iter()
        .map(|m| m.id.clone())
        .collect();
    assert_eq!(
        ids,
        vec!["text-ok", "empty-arr", "no-arch", "mixed", "nonarray"]
    );
}

#[test]
fn normalize_nous_prefix_sort() {
    let p = payload(json!([
        {"id": "zeta"},
        {"id": "nousresearch/a"},
        {"id": "mid"},
        {"id": "nousresearch/b"},
    ]));
    let ids: Vec<String> = normalize_nous_models(&p)
        .iter()
        .map(|m| m.id.clone())
        .collect();
    // nousresearch/ first (stable within group), then the rest.
    assert_eq!(ids, vec!["nousresearch/a", "nousresearch/b", "zeta", "mid"]);
}

#[test]
fn free_models_filter() {
    let p = payload(json!([
        {"id": "free-big", "context_length": 256000,
         "pricing": {"prompt": 0, "completion": "0"}},
        {"id": "free-small", "context_length": 128000,
         "pricing": {"prompt": 0, "completion": 0}},   // ctx < 200k → out
        {"id": "paid", "context_length": 999999,
         "pricing": {"prompt": 1, "completion": 0}},   // prompt ≠ 0 → out
        {"id": "free-nopricing", "context_length": 300000}, // no pricing → out
        {"id": "free-top", "top_provider": {"context_length": 200000},
         "pricing": {"prompt": "0.0", "completion": 0}},
    ]));
    let out = normalize_nous_free_models(&p);
    let ids: Vec<String> = out.iter().map(|m| m.id.clone()).collect();
    // Descending contextLength: 999999? no — paid excluded. free-top 200000,
    // free-big 256000 → big first.
    assert_eq!(ids, vec!["free-big", "free-top"]);
}

#[test]
fn api_key_probe() {
    let probe = create_nous_api_key_probe(&json!("sk-test"));
    assert_eq!(
        probe.url,
        "https://inference-api.nousresearch.com/v1/chat/completions"
    );
    assert_eq!(probe.method, "POST");
    assert_eq!(probe.authorization, "Bearer sk-test");
    assert_eq!(probe.content_type, "application/json");
    assert!(probe.body.contains("\"max_tokens\":1"));
    let v = probe.to_value();
    assert_eq!(
        v.pointer("/options/headers/Authorization").unwrap(),
        &json!("Bearer sk-test")
    );
    // Non-string apiKey → String() coercion.
    let probe = create_nous_api_key_probe(&json!(42));
    assert_eq!(probe.authorization, "Bearer 42");
    let probe = create_nous_api_key_probe(&json!(null));
    assert_eq!(probe.authorization, "Bearer null");
}

#[test]
fn api_key_status_checks() {
    for s in [json!(200), json!(204), json!(299), json!("250"), json!("0xC8")] {
        assert!(is_nous_api_key_accepted(&s), "s={s}");
    }
    for s in [json!(199), json!(300), json!("abc"), json!(null), json!(true)] {
        assert!(!is_nous_api_key_accepted(&s), "s={s}");
    }
    // getNousApiKeyValidationError: strict 401/403 numbers only.
    assert_eq!(
        get_nous_api_key_validation_error(&json!(401)),
        "Invalid or inactive API key"
    );
    assert_eq!(
        get_nous_api_key_validation_error(&json!(403)),
        "Invalid or inactive API key"
    );
    assert_eq!(
        get_nous_api_key_validation_error(&json!("401")),
        "Unable to verify API key (Nous returned 401)"
    );
    assert_eq!(
        get_nous_api_key_validation_error(&json!(500)),
        "Unable to verify API key (Nous returned 500)"
    );
    assert_eq!(
        get_nous_api_key_validation_error(&json!(null)),
        "Unable to verify API key (Nous returned null)"
    );
}
