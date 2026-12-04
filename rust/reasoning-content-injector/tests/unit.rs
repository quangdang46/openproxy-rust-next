//! Typed unit tests for `inject_reasoning_content` covering the
//! semantics of `open-sse/utils/reasoningContentInjector.js`.

use reasoninginjector_rs::inject_reasoning_content;
use serde_json::json;

fn body_with(messages: serde_json::Value) -> serde_json::Value {
    json!({"messages": messages})
}

#[test]
fn null_arg_throws_typeerror() {
    let err = inject_reasoning_content(&Value::Null).unwrap_err();
    assert!(err.starts_with("TypeError: Cannot destructure property 'provider'"), "{err}");
}

#[test]
fn primitive_arg_yields_undefined() {
    for arg in [json!(0), json!("x"), json!(true), json!({})] {
        assert_eq!(inject_reasoning_content(&arg).unwrap(), None, "arg={arg}");
    }
}

#[test]
fn no_rule_returns_body_unchanged() {
    let body = body_with(json!([{"role": "assistant", "content": "hi"}]));
    let arg = json!({"provider": "openai", "model": "gpt-5", "body": body});
    let out = inject_reasoning_content(&arg).unwrap().unwrap();
    assert_eq!(out["messages"][0].get("reasoning_content"), None);
    // Body object identity of content: unchanged clone.
    assert_eq!(out["messages"][0]["content"], "hi");
}

#[test]
fn missing_body_yields_none() {
    let arg = json!({"provider": "deepseek", "model": "deepseek-chat"});
    assert_eq!(inject_reasoning_content(&arg).unwrap(), None);
}

#[test]
fn provider_rule_injects_all_assistants() {
    let arg = json!({
        "provider": "deepseek",
        "model": "deepseek-chat",
        "body": body_with(json!([
            {"role": "user", "content": "u"},
            {"role": "assistant", "content": "a"},
            {"role": "assistant", "content": "b", "reasoning_content": "real"},
            {"role": "assistant", "content": "c", "reasoning_content": ""},
            {"role": "assistant", "content": "d", "tool_calls": []}
        ]))
    });
    let out = inject_reasoning_content(&arg).unwrap().unwrap();
    let msgs = out["messages"].as_array().unwrap();
    assert!(msgs[0].get("reasoning_content").is_none()); // user
    assert_eq!(msgs[1]["reasoning_content"], " "); // assistant, injected
    assert_eq!(msgs[2]["reasoning_content"], "real"); // already has one
    assert_eq!(msgs[3]["reasoning_content"], " "); // empty string → inject
    assert_eq!(msgs[4]["reasoning_content"], " "); // scope "all" ignores tool_calls
}

#[test]
fn kimi_toolcalls_scope_requires_tool_calls() {
    let arg = json!({
        "provider": "x",
        "model": "kimi-k2",
        "body": body_with(json!([
            {"role": "assistant", "content": "no tools"},
            {"role": "assistant", "content": "t", "tool_calls": [{"id": 1}]},
            {"role": "assistant", "content": "empty", "tool_calls": []}
        ]))
    });
    let out = inject_reasoning_content(&arg).unwrap().unwrap();
    let msgs = out["messages"].as_array().unwrap();
    assert!(msgs[0].get("reasoning_content").is_none());
    assert_eq!(msgs[1]["reasoning_content"], " ");
    assert!(msgs[2].get("reasoning_content").is_none());
}

#[test]
fn model_rule_case_insensitive() {
    // "deepseek" containment → scope "all" (case-insensitive).
    for model in ["DeepSeek-R1", "my-DEEPSEEK-v3", "xDeepSeekY"] {
        let arg = json!({
            "provider": "other",
            "model": model,
            "body": body_with(json!([{"role": "assistant", "content": "a"}]))
        });
        let out = inject_reasoning_content(&arg).unwrap().unwrap();
        assert_eq!(
            out["messages"][0]["reasoning_content"], " ",
            "model={model}"
        );
    }
    // "kimi-" prefix → scope "toolCalls" (case-insensitive): only
    // assistants carrying tool_calls are injected.
    for model in ["Kimi-K2", "KIMI-K2-Thinking"] {
        let arg = json!({
            "provider": "other",
            "model": model,
            "body": body_with(json!([
                {"role": "assistant", "content": "a"},
                {"role": "assistant", "content": "b", "tool_calls": [1]}
            ]))
        });
        let out = inject_reasoning_content(&arg).unwrap().unwrap();
        assert!(out["messages"][0].get("reasoning_content").is_none(), "model={model}");
        assert_eq!(out["messages"][1]["reasoning_content"], " ", "model={model}");
    }
    // "kimi" without the dash prefix → no rule.
    let arg = json!({
        "provider": "other",
        "model": "kimi",
        "body": body_with(json!([{"role": "assistant", "content": "a", "tool_calls": [1]}]))
    });
    let out = inject_reasoning_content(&arg).unwrap().unwrap();
    assert!(out["messages"][0].get("reasoning_content").is_none());
}

#[test]
fn provider_rule_wins_over_model_rule() {
    // provider "minimax" (scope all) + model "kimi-x" (scope toolCalls):
    // provider rule wins → "all" → assistant without tool_calls injected.
    let arg = json!({
        "provider": "minimax",
        "model": "kimi-k2",
        "body": body_with(json!([{"role": "assistant", "content": "a"}]))
    });
    let out = inject_reasoning_content(&arg).unwrap().unwrap();
    assert_eq!(out["messages"][0]["reasoning_content"], " ");
}

#[test]
fn deepseek_v4_pro_max_alias() {
    let arg = json!({
        "provider": "deepseek",
        "model": "deepseek-v4-pro-max",
        "body": {"messages": [], "reasoning_effort": "low", "keep": 1}
    });
    let out = inject_reasoning_content(&arg).unwrap().unwrap();
    assert_eq!(out["model"], "deepseek-v4-pro");
    assert_eq!(out["reasoning_effort"], "max");
    assert_eq!(out["extra_body"]["thinking"]["type"], "enabled");
    assert_eq!(out["keep"], 1);
    assert!(out.get("messages").is_some());
}

#[test]
fn deepseek_v4_pro_none_alias_removes_effort() {
    let arg = json!({
        "provider": "deepseek",
        "model": "deepseek-v4-pro-none",
        "body": {"messages": [], "reasoning_effort": "low"}
    });
    let out = inject_reasoning_content(&arg).unwrap().unwrap();
    assert_eq!(out["model"], "deepseek-v4-pro");
    assert!(out.get("reasoning_effort").is_none());
    assert_eq!(out["extra_body"]["thinking"]["type"], "disabled");
}

#[test]
fn alias_requires_deepseek_provider() {
    let arg = json!({
        "provider": "openrouter",
        "model": "deepseek-v4-pro-max",
        "body": {"messages": [], "reasoning_effort": "low"}
    });
    let out = inject_reasoning_content(&arg).unwrap().unwrap();
    // No alias; model contains "deepseek" → "all" rule still injects.
    assert!(out.get("model").is_none()); // body had no model member
    assert!(out.get("extra_body").is_none());
}

#[test]
fn alias_merges_existing_extra_body() {
    let arg = json!({
        "provider": "deepseek",
        "model": "deepseek-v4-pro-max",
        "body": {
            "messages": [],
            "extra_body": {"foo": 1, "thinking": {"budget": 5, "type": "old"}}
        }
    });
    let out = inject_reasoning_content(&arg).unwrap().unwrap();
    assert_eq!(out["extra_body"]["foo"], 1);
    assert_eq!(out["extra_body"]["thinking"]["budget"], 5);
    assert_eq!(out["extra_body"]["thinking"]["type"], "enabled");
}

#[test]
fn non_array_messages_throws() {
    let arg = json!({
        "provider": "deepseek",
        "model": "deepseek-chat",
        "body": {"messages": "not-an-array"}
    });
    let err = inject_reasoning_content(&arg).unwrap_err();
    assert_eq!(err, "TypeError: body.messages.map is not a function");
}

#[test]
fn falsy_messages_skips_injection() {
    for messages in [json!(null), json!([]), json!(false)] {
        // [] is truthy in JS! Only null/false/"" are falsy.
        let arg = json!({
            "provider": "deepseek",
            "model": "deepseek-chat",
            "body": {"messages": messages, "other": 1}
        });
        let out = inject_reasoning_content(&arg).unwrap().unwrap();
        if messages == json!([]) {
            assert_eq!(out["messages"], json!([]));
        } else {
            assert_eq!(out["messages"], messages);
        }
    }
}

use serde_json::Value;
