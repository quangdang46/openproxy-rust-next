//! Pure helpers ported from
//! `src/app/api/v1beta/models/[...path]/route.js` (path/action parsing,
//! native-model normalization, the model-id pattern and the
//! translated-response shaping); translator init, auth, credential
//! lookup, the Gemini fetch, streaming transforms and `handleChat`
//! stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

/// `GEMINI_NATIVE_BASE_URL` (`route.js:15`).
pub const GEMINI_NATIVE_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta/models";

/// `GEMINI_NATIVE_MODEL_PATTERN` (`route.js:17`):
/// `/^[a-zA-Z0-9_.:-]+$/`.
pub fn is_valid_native_model(model_id: &str) -> bool {
    !model_id.is_empty()
        && model_id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b':' | b'-'))
}

/// Resolves `{ provider, model, action }` from the path segments
/// (`route.js:64-84`): with ≥2 segments the model is
/// `` `${provider}/${modelName}` ``; the action is
/// `":streamGenerateContent"` when the model-action segment contains
/// it, else `":generateContent"`; both suffixes are stripped from the
/// model name (first occurrence each, in that order).
pub fn parse_path(path: &[String]) -> (String, String, bool) {
    let (provider, model_action) = if path.len() >= 2 {
        (Some(path[0].clone()), path[1].clone())
    } else {
        (None, path.first().cloned().unwrap_or_default())
    };
    let stream = model_action.contains(":streamGenerateContent");
    let action = if stream { ":streamGenerateContent" } else { ":generateContent" };
    let model_name = model_action
        .replacen(":streamGenerateContent", "", 1)
        .replacen(":generateContent", "", 1);
    let model = match provider {
        Some(p) => format!("{p}/{model_name}"),
        None => model_name,
    };
    (model, action.to_string(), stream)
}

/// `normalizeGeminiNativeModel` (`route.js:138-142`): strips a leading
/// `models/` then a leading `gemini/` prefix.
pub fn normalize_native_model(model: &str) -> String {
    let step = model.strip_prefix("models/").unwrap_or(model);
    step.strip_prefix("gemini/").unwrap_or(step).to_string()
}

/// `FINISH_REASON_MAP` (`route.js:413-418`); unknown finish reasons
/// map to `"STOP"` (call sites at `route.js:487,563`).
pub fn finish_reason(finish: Option<&str>) -> &'static str {
    match finish {
        Some("stop") | Some("tool_calls") => "STOP",
        Some("length") => "MAX_TOKENS",
        Some("content_filter") => "SAFETY",
        _ => "STOP",
    }
}

fn truthy_str(v: &Value) -> Option<&str> {
    v.as_str().filter(|s| !s.is_empty())
}

/// The `{ text, thought? }` parts list from a message-ish value
/// (`route.js:557-561`): a truthy `reasoning_content` first (with
/// `thought: true`), then the content (missing → `""`).
pub fn message_parts(message: &Value, content_key: &str) -> Vec<Value> {
    let mut parts = Vec::new();
    if let Some(rc) = message.get("reasoning_content").and_then(truthy_str) {
        parts.push(json!({ "text": rc, "thought": true }));
    }
    let content = message.get(content_key).and_then(Value::as_str).unwrap_or_default();
    parts.push(json!({ "text": content }));
    parts
}

fn usage_metadata(usage: &Value) -> Map<String, Value> {
    let num = |k: &str| usage.get(k).and_then(Value::as_i64).unwrap_or(0);
    let mut m = Map::new();
    m.insert("promptTokenCount".into(), json!(num("prompt_tokens")));
    m.insert("candidatesTokenCount".into(), json!(num("completion_tokens")));
    m.insert("totalTokenCount".into(), json!(num("total_tokens")));
    if let Some(rt) = usage.get("completion_tokens_details").and_then(|d| d.get("reasoning_tokens")) {
        if !matches!(rt, Value::Null | Value::Bool(false)) {
            m.insert("thoughtsTokenCount".into(), rt.clone());
        }
    }
    m
}

/// `convertOpenAIResponseToGemini` shaping (`route.js:565-586`):
/// `{ candidates: [{ content: { role: "model", parts }, finishReason,
/// index: 0 }], modelVersion }` plus `usageMetadata` when the body
/// carries `usage`.
pub fn gemini_response(body: &Value, model: &str) -> Value {
    let choice = body.get("choices").and_then(Value::as_array).and_then(|c| c.first());
    let (parts, finish) = match choice {
        Some(ch) => {
            let message = ch.get("message").cloned().unwrap_or(Value::Null);
            let p = message_parts(&message, "content");
            let f = ch.get("finish_reason").and_then(Value::as_str).map(|fr| finish_reason(Some(fr))).unwrap_or("STOP");
            (p, f)
        }
        None => (vec![json!({ "text": "" })], "STOP"),
    };
    let mut out = json!({
        "candidates": [{
            "content": { "role": "model", "parts": parts },
            "finishReason": finish,
            "index": 0,
        }],
        "modelVersion": body.get("model").and_then(truthy_str).unwrap_or(model),
    });
    if let Some(usage) = body.get("usage") {
        if !matches!(usage, Value::Null) {
            out["usageMetadata"] = Value::Object(usage_metadata(usage));
        }
    }
    out
}

/// OPTIONS handler — stays JS (Response with CORS headers).
pub async fn options() -> Result<Value, String> {
    Err("js_only: OPTIONS route handler stays JS".to_string())
}

/// POST handler — stays JS (translator init, auth, streaming, fetch).
pub async fn post(request: Value, arg1: Value, stdout: &mut String) -> Result<Value, String> {
    let _ = (&request, &arg1, stdout);
    Err("js_only: POST route handler stays JS".to_string())
}
