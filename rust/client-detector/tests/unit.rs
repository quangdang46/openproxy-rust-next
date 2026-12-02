//! Typed unit tests for client detection.

use clientdetector_rs::{ClientTool, detect_client_tool, is_native_passthrough};
use serde_json::{Value, json};

fn headers(pairs: &[(&str, &str)]) -> Value {
    let mut m = serde_json::Map::new();
    for (k, v) in pairs {
        m.insert((*k).to_string(), json!(v));
    }
    Value::Object(m)
}

#[test]
fn detect_ua_heuristics() {
    let ua = |s: &str| headers(&[("user-agent", s)]);
    assert_eq!(
        detect_client_tool(Some(&ua("GitHubCopilotChat/1.0")), None).unwrap(),
        Some(ClientTool::GithubCopilot)
    );
    assert_eq!(
        detect_client_tool(Some(&ua("claude-cli/2.0")), None).unwrap(),
        Some(ClientTool::Claude)
    );
    assert_eq!(
        detect_client_tool(Some(&ua("gemini-cli/1")), None).unwrap(),
        Some(ClientTool::GeminiCli)
    );
    assert_eq!(
        detect_client_tool(Some(&ua("codex-tui/1")), None).unwrap(),
        Some(ClientTool::Codex)
    );
    assert_eq!(
        detect_client_tool(Some(&ua("deepseek-tui/1")), None).unwrap(),
        Some(ClientTool::DeepseekTui)
    );
    assert_eq!(detect_client_tool(Some(&ua("curl/8")), None).unwrap(), None);
}

#[test]
fn detect_header_and_body_paths() {
    assert_eq!(
        detect_client_tool(Some(&headers(&[("x-app", "cli")])), None).unwrap(),
        Some(ClientTool::Claude)
    );
    assert_eq!(
        detect_client_tool(Some(&headers(&[("openai-intent", "conversation-panel")])), None)
            .unwrap(),
        Some(ClientTool::GithubCopilot)
    );
    // x-initiator fallback: falsy lowercase falls through to X-Initiator.
    let mut h = serde_json::Map::new();
    h.insert("x-initiator".into(), json!(""));
    h.insert("X-Initiator".into(), json!("user"));
    assert_eq!(
        detect_client_tool(Some(&Value::Object(h)), None).unwrap(),
        Some(ClientTool::GithubCopilot)
    );
    // body.userAgent === "antigravity" (strict).
    let body = json!({"userAgent": "antigravity"});
    assert_eq!(
        detect_client_tool(None, Some(&body)).unwrap(),
        Some(ClientTool::Antigravity)
    );
    let body2 = json!({"userAgent": "Antigravity"});
    assert_eq!(detect_client_tool(None, Some(&body2)).unwrap(), None);
    // originator codex_ prefix.
    assert_eq!(
        detect_client_tool(Some(&headers(&[("originator", "codex_cli_rs")])), None).unwrap(),
        Some(ClientTool::Codex)
    );
}

#[test]
fn detect_null_dereferences() {
    assert_eq!(
        detect_client_tool(Some(&Value::Null), None).unwrap_err(),
        "Cannot read properties of null (reading 'user-agent')"
    );
    // headers ok, body null → userAgent read error (after header reads).
    assert_eq!(
        detect_client_tool(Some(&headers(&[])), Some(&Value::Null)).unwrap_err(),
        "Cannot read properties of null (reading 'userAgent')"
    );
    // undefined (None) → {} defaults, no error.
    assert_eq!(detect_client_tool(None, None).unwrap(), None);
}

#[test]
fn detect_truthy_non_string_header_errors() {
    let mut h = serde_json::Map::new();
    h.insert("user-agent".into(), json!(5));
    let err = detect_client_tool(Some(&Value::Object(h)), None).unwrap_err();
    assert!(err.contains("toLowerCase is not a function"), "{err}");
    // Falsy non-strings are fine (|| "" path).
    let mut h2 = serde_json::Map::new();
    h2.insert("user-agent".into(), json!(0));
    h2.insert("x-app".into(), json!(false));
    assert_eq!(detect_client_tool(Some(&Value::Object(h2)), None).unwrap(), None);
}

#[test]
fn native_passthrough_table() {
    let s = |v: &str| json!(v);
    assert!(is_native_passthrough(Some(&s("claude")), Some(&s("anthropic"))).unwrap());
    assert!(is_native_passthrough(Some(&s("claude")), Some(&s("claude"))).unwrap());
    assert!(!is_native_passthrough(Some(&s("claude")), Some(&s("openai"))).unwrap());
    assert!(is_native_passthrough(Some(&s("codex")), Some(&s("codex"))).unwrap());
    assert!(is_native_passthrough(Some(&s("gemini-cli")), Some(&s("gemini-cli"))).unwrap());
    assert!(is_native_passthrough(Some(&s("antigravity")), Some(&s("antigravity"))).unwrap());
    // anthropic-compatible* normalizes to anthropic.
    assert!(is_native_passthrough(Some(&s("claude")), Some(&s("anthropic-compatible-v1"))).unwrap());
    // Unknown tool → false.
    assert!(!is_native_passthrough(Some(&s("curl")), Some(&s("anthropic"))).unwrap());
    // Falsy clientTool → false without touching provider.
    assert!(!is_native_passthrough(Some(&json!("")), None).unwrap());
    assert!(!is_native_passthrough(None, None).unwrap());
    assert!(!is_native_passthrough(Some(&Value::Null), Some(&Value::Null)).unwrap());
}

#[test]
fn native_passthrough_key_coercion_and_errors() {
    // Number/bool/array/object keys coerce via JS String(v).
    assert!(!is_native_passthrough(Some(&json!(5)), Some(&json!("x"))).unwrap());
    // ["claude"] joins to "claude" → hits the table.
    assert!(is_native_passthrough(Some(&json!(["claude"])), Some(&json!("claude"))).unwrap());
    // ["a","b"] joins to "a,b" → no table hit.
    assert!(!is_native_passthrough(Some(&json!(["a", "b"])), Some(&json!("claude"))).unwrap());
    // Proto-member keys → includes TypeError.
    for key in ["__proto__", "constructor", "toString", "valueOf"] {
        let err = is_native_passthrough(Some(&json!(key)), Some(&json!("x"))).unwrap_err();
        assert_eq!(err, "nativeProviders.includes is not a function");
    }
    // provider errors: undefined / null / non-string.
    assert_eq!(
        is_native_passthrough(Some(&json!("claude")), None).unwrap_err(),
        "Cannot read properties of undefined (reading 'startsWith')"
    );
    assert_eq!(
        is_native_passthrough(Some(&json!("claude")), Some(&Value::Null)).unwrap_err(),
        "Cannot read properties of null (reading 'startsWith')"
    );
    assert_eq!(
        is_native_passthrough(Some(&json!("claude")), Some(&json!(42))).unwrap_err(),
        "provider.startsWith is not a function"
    );
}
