//! Typed unit tests for `dedupe_tools` covering the semantics of
//! `open-sse/utils/toolDeduper.js`.

use serde_json::json;
use tooldeduper_rs::{DedupeOptions, apply_edits, dedupe_tools};

fn opts(client_tool: Option<&str>, model: Option<&str>, messages: Option<serde_json::Value>) -> DedupeOptions {
    DedupeOptions {
        client_tool: client_tool.map(|s| json!(s)),
        model: model.map(|s| json!(s)),
        messages,
    }
}

#[test]
fn non_array_tools_passthrough() {
    for tools in [json!(null), json!("x"), json!({"a": 1}), json!([])] {
        let out = dedupe_tools(&tools, None);
        assert_eq!(out.tools, tools);
        assert!(out.stripped.is_empty());
        assert!(out.edits.is_empty());
    }
}

#[test]
fn no_options_keeps_everything() {
    let tools = json!([{"name": "a"}, {"name": "a"}, {"name": "b"}]);
    let out = dedupe_tools(&tools, None);
    assert_eq!(out.tools, tools);
    assert!(out.stripped.is_empty());
}

#[test]
fn claude_mcp_trigger_strips_builtins() {
    let tools = json!([
        {"name": "WebSearch"},
        {"name": "WebFetch"},
        {"name": "mcp__workspace__web_fetch"},
        {"name": "mcp__exa__web_search_exa"},
        {"name": "other"}
    ]);
    let o = opts(Some("claude"), None, Some(json!([])));
    let out = dedupe_tools(&tools, Some(&o));
    let names: Vec<&str> = out
        .tools
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["mcp__exa__web_search_exa", "other"]);
    assert_eq!(
        out.stripped,
        vec![json!("WebSearch"), json!("WebFetch"), json!("mcp__workspace__web_fetch")]
    );
}

#[test]
fn claude_rules_require_trigger() {
    // WebSearch alone (no MCP trigger) is kept.
    let tools = json!([{"name": "WebSearch"}, {"name": "mcp__exa__web_search_exa"}]);
    let o = opts(Some("claude"), None, None);
    let out = dedupe_tools(&tools, Some(&o));
    assert_eq!(out.tools.as_array().unwrap().len(), 1);
    assert_eq!(out.tools[0]["name"], "mcp__exa__web_search_exa");
}

#[test]
fn non_claude_client_tool_skips_mcp_rules() {
    let tools = json!([{"name": "WebSearch"}, {"name": "mcp__exa__web_search_exa"}]);
    let o = opts(Some("codex"), None, None);
    let out = dedupe_tools(&tools, Some(&o));
    assert_eq!(out.tools.as_array().unwrap().len(), 2);
    assert!(out.stripped.is_empty());
}

#[test]
fn deepseek_dedup_first_wins() {
    let tools = json!([{"name": "a"}, {"name": "b"}, {"name": "a"}, {"name": "a"}]);
    let o = opts(None, Some("deepseek-v4-pro"), None);
    let out = dedupe_tools(&tools, Some(&o));
    assert_eq!(out.tools.as_array().unwrap().len(), 2);
    assert_eq!(out.stripped, vec![json!("a"), json!("a")]);
}

#[test]
fn deepseek_model_id_normalization() {
    // (level) suffix strip, last / segment, case-insensitive prefix.
    for model in [
        "deepseek-chat",
        "deepseek-v4-pro(high)",
        "vendor/DeepSeek-V3",
        "openrouter/deepseek/deepseek-r1",
    ] {
        let tools = json!([{"name": "x"}, {"name": "x"}]);
        let o = opts(None, Some(model), None);
        let out = dedupe_tools(&tools, Some(&o));
        assert_eq!(out.tools.as_array().unwrap().len(), 1, "model={model}");
    }
    // Non-deepseek ids do not dedup.
    for model in ["gpt-5", "deepseek", "mydeepseek-chat", ""] {
        let tools = json!([{"name": "x"}, {"name": "x"}]);
        let o = opts(None, Some(model), None);
        let out = dedupe_tools(&tools, Some(&o));
        assert_eq!(out.tools.as_array().unwrap().len(), 2, "model={model}");
    }
}

#[test]
fn function_name_fallback() {
    let tools = json!([
        {"function": {"name": "fn_a"}},
        {"function": {"name": "fn_a"}},
        {"name": ""}
    ]);
    let o = opts(None, Some("deepseek-chat"), None);
    let out = dedupe_tools(&tools, Some(&o));
    // Empty-string names are falsy → skipped by the dedup scan, kept.
    assert_eq!(out.tools.as_array().unwrap().len(), 2);
    assert_eq!(out.stripped, vec![json!("fn_a")]);
}

#[test]
fn tool_reference_edits_rewrite_messages() {
    let tools = json!([
        {"name": "WebSearch"},
        {"name": "mcp__exa__web_search_exa"}
    ]);
    let messages = json!([
        {"role": "user", "content": [{"type": "text", "text": "hi"}]},
        {"role": "assistant", "content": [
            {"type": "tool_result", "tool_use_id": "t1", "content": [
                {"type": "tool_reference", "tool_name": "WebSearch"},
                {"type": "text", "text": "keep me"}
            ]},
            {"type": "tool_result", "content": [
                {"type": "tool_reference", "tool_name": "WebSearch"}
            ]}
        ]}
    ]);
    let o = opts(Some("claude"), None, Some(messages.clone()));
    let out = dedupe_tools(&tools, Some(&o));
    assert_eq!(out.edits.len(), 2);

    let mut applied = messages;
    apply_edits(&mut applied, &out.edits);
    // First block: kept part preserved.
    assert_eq!(
        applied[1]["content"][0]["content"],
        json!([{"type": "text", "text": "keep me"}])
    );
    // Second block: all parts removed → unavailable note.
    assert_eq!(
        applied[1]["content"][1]["content"],
        json!([{"type": "text", "text": "[Tool WebSearch is unavailable]"}])
    );
}

#[test]
fn edits_ignore_out_of_range() {
    let mut messages = json!([{"content": []}]);
    apply_edits(
        &mut messages,
        &[tooldeduper_rs::ContentEdit {
            msg: 5,
            block: 0,
            content: json!([]),
        }],
    );
    assert_eq!(messages, json!([{"content": []}]));
}
