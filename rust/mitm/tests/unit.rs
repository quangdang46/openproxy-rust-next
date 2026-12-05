//! Typed unit tests for mitm.

use mitm::{
    apply_antigravity_ide_version_override, extract_model, get_tool_for_host,
    is_chat_request, quote_ps, rewrite_antigravity_user_agent,
};
use serde_json::{Value, json};

fn s(v: &str) -> Value {
    Value::String(v.to_string())
}

#[test]
fn rewrite_user_agent() {
    // Non-string / non-matching input passes through unchanged.
    assert_eq!(
        rewrite_antigravity_user_agent(json!(42), s("2.0.0")).unwrap(),
        json!(42)
    );
    assert_eq!(
        rewrite_antigravity_user_agent(s("curl/8"), s("2.0.0")).unwrap(),
        s("curl/8")
    );
    // Matching UA: version segment replaced, rest preserved.
    let out = rewrite_antigravity_user_agent(
        s("antigravity/1.2.3 (x) other"),
        s("9.9.9"),
    )
    .unwrap();
    assert_eq!(out, s("antigravity/9.9.9 (x) other"));
    // Version arg coerces via String().
    let out = rewrite_antigravity_user_agent(s("antigravity/1.0"), json!(7)).unwrap();
    assert_eq!(out, s("antigravity/7"));
}

#[test]
fn tool_for_host_cases() {
    assert_eq!(
        get_tool_for_host(s("api.individual.githubcopilot.com:443")).unwrap(),
        s("copilot")
    );
    assert_eq!(
        get_tool_for_host(s("daily-cloudcode-pa.googleapis.com")).unwrap(),
        s("antigravity")
    );
    assert_eq!(
        get_tool_for_host(s("runtime.us-east-1.kiro.dev")).unwrap(),
        s("kiro")
    );
    assert_eq!(get_tool_for_host(s("api2.cursor.sh")).unwrap(), s("cursor"));
    assert_eq!(get_tool_for_host(s("example.com")).unwrap(), Value::Null);
    assert_eq!(get_tool_for_host(json!(null)).unwrap(), Value::Null);
    // Truthy non-string → TypeError message (no prefix).
    assert_eq!(
        get_tool_for_host(json!(5)).unwrap_err(),
        "(host || \"\").split is not a function"
    );
}

#[test]
fn chat_request_cases() {
    let req = json!({"url": "https://x.googleapis.com/v1beta/models/g:generateContent"});
    assert_eq!(is_chat_request(s("antigravity"), req.clone()).unwrap(), json!(true));
    assert_eq!(
        is_chat_request(s("antigravity"), json!({"url": "https://x/other"})).unwrap(),
        json!(false)
    );
    // kiro: x-amz-target header check.
    let kiro = json!({
        "url": "https://q.us-east-1.amazonaws.com/",
        "headers": {"x-amz-target": "AmazonCodeWhispererService.GenerateAssistantResponse"}
    });
    assert_eq!(is_chat_request(s("kiro"), kiro).unwrap(), json!(true));
    // Object.prototype member key → patterns.some TypeError.
    assert_eq!(
        is_chat_request(s("constructor"), json!({"url": "x"})).unwrap_err(),
        "patterns.some is not a function"
    );
}

#[test]
fn extract_model_cases() {
    // URL match wins.
    assert_eq!(
        extract_model(s("https://h/v1beta/models/gemini-pro:generateContent"), json!(null))
            .unwrap(),
        s("gemini-pro")
    );
    // JSON body model fallback.
    let body = json!({"$buffer": b"{\"model\":\"models/foo\"}".iter().map(|b| *b as u64).collect::<Vec<_>>()});
    // JS returns the raw `model` value (cleanModelName is only used
    // for the tiered-name check).
    assert_eq!(extract_model(s("https://h/x"), body).unwrap(), s("models/foo"));
    // Binary body → urlModel only.
    let bin = json!({"$buffer": vec![0u64, 1, 2, 3]});
    assert_eq!(
        extract_model(s("https://h/v1beta/models/m1:x"), bin).unwrap(),
        s("m1")
    );
    // url non-string → TypeError message.
    assert_eq!(
        extract_model(json!(5), json!(null)).unwrap_err(),
        "url.match is not a function"
    );
}

#[test]
fn quote_ps_escapes() {
    assert_eq!(quote_ps(s("it's")).unwrap(), s("'it''s'"));
    assert_eq!(quote_ps(json!(42)).unwrap(), s("'42'"));
    assert_eq!(quote_ps(json!(["a", "b"])).unwrap(), s("'a,b'"));
}

#[test]
fn apply_override_passthrough() {
    // Non-generation URL → applied:false, inputs echoed.
    let body = json!({"$buffer": vec![123u64, 34, 125]});
    let headers = json!({"user-agent": "antigravity/1.0"});
    let out = apply_antigravity_ide_version_override(
        body.clone(),
        headers.clone(),
        s("https://h/v1/chat"),
    )
    .unwrap();
    assert_eq!(out["applied"], json!(false));
    assert_eq!(out["bodyBuffer"], body);
    // Non-string requestUrl → TypeError propagates.
    assert_eq!(
        apply_antigravity_ide_version_override(body, headers, json!(7)).unwrap_err(),
        "requestUrl?.includes is not a function"
    );
}
