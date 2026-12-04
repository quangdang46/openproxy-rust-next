//! Typed unit tests for `bearer_auth` / `get_embedding_adapter`.

use embedding_providers::{bearer_auth, get_embedding_adapter, BearerCredentials, EmbeddingAdapter};
use serde_json::{json, Value};

fn creds(api_key: Option<Value>, access_token: Option<Value>) -> BearerCredentials {
    BearerCredentials {
        api_key,
        access_token,
    }
}

fn s(v: &str) -> Value {
    Value::String(v.to_string())
}

#[test]
fn bearer_prefers_truthy_api_key() {
    assert_eq!(
        bearer_auth(&creds(Some(s("k")), Some(s("t")))),
        "Bearer k"
    );
    assert_eq!(bearer_auth(&creds(Some(s("k")), None)), "Bearer k");
}

#[test]
fn bearer_falls_back_to_access_token() {
    assert_eq!(
        bearer_auth(&creds(Some(s("")), Some(s("tok")))),
        "Bearer tok"
    );
    assert_eq!(bearer_auth(&creds(Some(json!(0)), Some(json!(null)))), "Bearer null");
    assert_eq!(
        bearer_auth(&creds(Some(json!(0)), Some(json!(false)))),
        "Bearer false"
    );
}

#[test]
fn bearer_access_token_used_verbatim_when_falsy() {
    // `{apiKey: "", accessToken: null}` → "Bearer null" (not "undefined").
    assert_eq!(
        bearer_auth(&creds(Some(s("")), Some(Value::Null))),
        "Bearer null"
    );
    assert_eq!(
        bearer_auth(&creds(Some(Value::Null), Some(json!(7)))),
        "Bearer 7"
    );
}

#[test]
fn bearer_both_absent_is_undefined() {
    assert_eq!(bearer_auth(&BearerCredentials::default()), "Bearer undefined");
    assert_eq!(
        bearer_auth(&creds(Some(s("providerSpecificData")), None)),
        "Bearer providerSpecificData"
    );
}

#[test]
fn bearer_values_are_tostringd() {
    assert_eq!(bearer_auth(&creds(Some(json!({"x": 1})), None)), "Bearer [object Object]");
    assert_eq!(bearer_auth(&creds(Some(json!(["a", "b"])), None)), "Bearer a,b");
    assert_eq!(bearer_auth(&creds(Some(json!(5)), None)), "Bearer 5");
    assert_eq!(bearer_auth(&creds(Some(json!(["a"])), None)), "Bearer a");
}

#[test]
fn adapter_dispatch_exact_keys() {
    for id in [
        "openai", "openrouter", "mistral", "voyage-ai", "fireworks", "together", "nebius",
        "nvidia", "jina-ai", "vercel-ai-gateway",
    ] {
        assert_eq!(
            get_embedding_adapter(id),
            Some(EmbeddingAdapter::OpenAiCompatible(id.to_string())),
            "{id}"
        );
    }
    assert_eq!(get_embedding_adapter("gemini"), Some(EmbeddingAdapter::Gemini));
    assert_eq!(get_embedding_adapter("google_ai_studio"), Some(EmbeddingAdapter::Gemini));
    assert_eq!(get_embedding_adapter("github"), Some(EmbeddingAdapter::Github));
    assert_eq!(
        get_embedding_adapter("selfhosted-embedding"),
        Some(EmbeddingAdapter::SelfHostedEmbedding)
    );
    assert_eq!(get_embedding_adapter("ollama-local"), Some(EmbeddingAdapter::OllamaLocal));
}

#[test]
fn adapter_prefix_fallback() {
    assert_eq!(
        get_embedding_adapter("openai-compatible-foo"),
        Some(EmbeddingAdapter::OpenAiCompatNode)
    );
    assert_eq!(
        get_embedding_adapter("custom-embedding-bar"),
        Some(EmbeddingAdapter::OpenAiCompatNode)
    );
    // Bare prefixes still match (JS startsWith, not segment match).
    assert_eq!(
        get_embedding_adapter("openai-compatible-"),
        Some(EmbeddingAdapter::OpenAiCompatNode)
    );
}

#[test]
fn adapter_unknown_and_case_sensitive() {
    for p in ["x", "OPENAI", "Gemini", "OpenAI-Compat", " selfhosted-embedding", "openai ", "a,b", "null", "undefined"] {
        assert_eq!(get_embedding_adapter(p), None, "{p}");
    }
}
