//! Replay the rust-anything recorded corpus (`cases.jsonl`, 93 cases
//! generated against the JS original) through the typed API.
//!
//! `bearerAuth`: recorded arg is the raw creds value. Plain objects map
//! to `BearerCredentials { api_key, access_token }`; non-object creds
//! collapse to both-`None` (JS property reads on primitives yield
//! `undefined` → `"Bearer undefined"`). Expected `ok` is
//! `{"Authorization": "Bearer …"}` — compared against the header value.
//! `null` creds (JS TypeError) and marker objects are skipped.
//!
//! `getEmbeddingAdapter`: recorded arg must be a plain string. Expected
//! `ok` is `null` or an adapter-object shape (`$function` markers / `{}`
//! for `__proto__` / `$function` for Object.prototype members). The
//! typed enum cannot distinguish which own adapter the wire shape
//! represents, so adapter-object results assert `is_some()`; `null`
//! asserts `is_none()`; `{}`/`$function` proto-member results are
//! skipped (documented `INTENTIONAL_CHANGE` divergence).

use embedding_providers::{bearer_auth, get_embedding_adapter, BearerCredentials, EmbeddingAdapter};
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn is_marker(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')))
}

fn contains_marker(v: &Value) -> bool {
    is_marker(v)
        || v.as_array().is_some_and(|a| a.iter().any(contains_marker))
        || v.as_object().is_some_and(|o| o.values().any(contains_marker))
}

/// Map the recorded adapter-object `ok` to the enum variant it must be —
/// `None` = skip (proto-member shapes), `Some(None)` = assert `None`,
/// `Some(Some(kind))` = assert that variant.
fn expected_adapter(ok: &Value, provider: &str) -> Option<Option<EmbeddingAdapter>> {
    if ok.is_null() {
        return Some(None);
    }
    let Value::Object(o) = ok else { return None };
    // `{}` → "__proto__" → Object.prototype (not an adapter in typed API).
    if o.is_empty() {
        return None;
    }
    // `{"$function": name}` → Object.prototype member — skip.
    if o.len() == 1 && o.contains_key("$function") {
        return None;
    }
    // Adapter object: four $function props. The wire can't distinguish
    // variants — assert `is_some` via a wildcard: return the variant the
    // provider string itself implies (exact keys) or OpenAiCompatNode for
    // prefixes; for the shared openai-compat ids any variant check would
    // be wrong, so signal "any adapter" with a sentinel.
    Some(match provider {
        "gemini" | "google_ai_studio" => Some(EmbeddingAdapter::Gemini),
        "github" => Some(EmbeddingAdapter::Github),
        "selfhosted-embedding" => Some(EmbeddingAdapter::SelfHostedEmbedding),
        "ollama-local" => Some(EmbeddingAdapter::OllamaLocal),
        _ if provider.starts_with("openai-compatible-")
            || provider.starts_with("custom-embedding-") =>
        {
            Some(EmbeddingAdapter::OpenAiCompatNode)
        }
        _ => {
            // One of the 10 openai-compat ids — variant carries the id.
            Some(EmbeddingAdapter::OpenAiCompatible(provider.to_string()))
        }
    })
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case is JSON");
        let Some(args) = case.get("args").and_then(Value::as_array) else {
            skipped += 1;
            continue;
        };
        let Some(arg) = args.first() else {
            skipped += 1;
            continue;
        };
        let Some(expected) = case.get("ok") else {
            // Recorded JS throw (null creds TypeError, bad provider, …).
            skipped += 1;
            continue;
        };
        if contains_marker(arg) {
            skipped += 1;
            continue;
        }
        match case["fn"].as_str() {
            Some("bearerAuth") => {
                // null creds → JS TypeError (no ok anyway); primitives
                // collapse to both-None.
                if arg.is_null() {
                    skipped += 1;
                    continue;
                }
                let creds = match arg {
                    Value::Object(o) => BearerCredentials {
                        api_key: o.get("apiKey").cloned(),
                        access_token: o.get("accessToken").cloned(),
                    },
                    _ => BearerCredentials::default(),
                };
                replayed += 1;
                let got = bearer_auth(&creds);
                let want = expected["Authorization"].as_str().unwrap_or("");
                if got != want {
                    mismatches.push(format!("{case} → got {got:?}, want {want:?}"));
                }
            }
            Some("getEmbeddingAdapter") => {
                let Some(provider) = arg.as_str() else {
                    skipped += 1;
                    continue;
                };
                let Some(want) = expected_adapter(expected, provider) else {
                    skipped += 1;
                    continue;
                };
                replayed += 1;
                let got = get_embedding_adapter(provider);
                if got != want {
                    mismatches.push(format!("{case} → got {got:?}, want {want:?}"));
                }
            }
            _ => skipped += 1,
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    assert!(replayed >= 60, "only {replayed} cases replayed");
}
