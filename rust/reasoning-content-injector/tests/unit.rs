//! Typed domain tests for the reasoning injector.

use reasoninginjector_rs::{
    DEEPSEEK_V4_PRO, DeepSeekAlias, InjectInput, InjectionRule, PLACEHOLDER,
    inject_reasoning_content,
};
use serde_json::{Value, json};

fn inject(provider: Option<&str>, model: Option<&str>, body: Value) -> Value {
    let input = InjectInput {
        provider: provider.map(str::to_owned),
        model: model.map(str::to_owned),
        body,
    };
    inject_reasoning_content(&input)
        .expect("no TypeError expected")
        .into_body()
}

#[test]
fn provider_rules_win_and_cover_all_assistant_messages() {
    for provider in ["deepseek", "minimax", "minimax-cn", "opencode"] {
        let input = InjectInput {
            provider: Some(provider.into()),
            model: Some("unrelated".into()),
            body: json!({"messages": [
                {"role": "assistant", "content": "a"},
                {"role": "assistant", "tool_calls": []},
                {"role": "user", "content": "u"}
            ]}),
        };
        assert_eq!(
            input.rule(),
            Some(InjectionRule::All),
            "provider {provider}"
        );
        let out = inject_reasoning_content(&input).unwrap().into_body();
        let msgs = out["messages"].as_array().unwrap();
        assert_eq!(msgs[0]["reasoning_content"], PLACEHOLDER);
        assert_eq!(msgs[1]["reasoning_content"], PLACEHOLDER);
        assert!(msgs[2].get("reasoning_content").is_none());
    }
}

#[test]
fn model_rules_are_first_match_and_case_insensitive() {
    let input = InjectInput {
        provider: Some("openai".into()),
        model: Some("KIMI-K2-Thinking".into()),
        body: json!({}),
    };
    assert_eq!(input.rule(), Some(InjectionRule::ToolCalls));
    let input = InjectInput {
        provider: None,
        model: Some("my-DeepSeek-r1".into()),
        body: json!({}),
    };
    assert_eq!(input.rule(), Some(InjectionRule::All));
    // "kimi" without the dash does not match /^kimi-/i.
    let input = InjectInput {
        provider: None,
        model: Some("kimi".into()),
        body: json!({}),
    };
    assert_eq!(input.rule(), None);
    // Provider rule wins even when the model would match a model rule.
    let input = InjectInput {
        provider: Some("minimax".into()),
        model: Some("kimi-k2".into()),
        body: json!({}),
    };
    assert_eq!(input.rule(), Some(InjectionRule::All));
}

#[test]
fn toolcalls_scope_requires_nonempty_array_and_preserves_existing_reasoning() {
    let out = inject(
        Some("openai"),
        Some("kimi-k2"),
        json!({"messages": [
            {"role": "assistant"},
            {"role": "assistant", "tool_calls": []},
            {"role": "assistant", "tool_calls": [{}]},
            {"role": "assistant", "tool_calls": [{}], "reasoning_content": "keep"},
            {"role": "assistant", "tool_calls": [{}], "reasoning_content": ""},
            {"role": "assistant", "tool_calls": "not-array"},
            {"role": "Assistant", "tool_calls": [{}]}
        ]}),
    );
    let msgs = out["messages"].as_array().unwrap();
    assert!(msgs[0].get("reasoning_content").is_none());
    assert!(msgs[1].get("reasoning_content").is_none());
    assert_eq!(msgs[2]["reasoning_content"], PLACEHOLDER);
    assert_eq!(msgs[3]["reasoning_content"], "keep");
    assert_eq!(msgs[4]["reasoning_content"], PLACEHOLDER);
    assert!(msgs[5].get("reasoning_content").is_none());
    assert!(msgs[6].get("reasoning_content").is_none());
}

#[test]
fn no_rule_or_falsy_messages_pass_body_through_unmodified() {
    let body = json!({"model": "gpt-4", "messages": [{"role": "assistant"}]});
    assert_eq!(inject(Some("openai"), Some("gpt-4"), body.clone()), body);
    for falsy in [json!(null), json!(0), json!(false), json!(""), json!([])] {
        let body = json!({"messages": falsy});
        assert_eq!(inject(Some("deepseek"), Some("x"), body.clone()), body);
    }
    let body = json!({"other": 1});
    assert_eq!(inject(Some("deepseek"), Some("x"), body.clone()), body);
}

#[test]
fn truthy_non_array_messages_throws_bare_v8_message() {
    for messages in [json!({}), json!("ab"), json!(7), json!(true)] {
        let input = InjectInput {
            provider: Some("deepseek".into()),
            model: Some("x".into()),
            body: json!({"messages": messages}),
        };
        assert_eq!(
            inject_reasoning_content(&input).unwrap_err(),
            "TypeError: body.messages.map is not a function"
        );
    }
}

#[test]
fn deepseek_pro_alias_rewrites_model_effort_and_thinking_before_injection() {
    let input = InjectInput {
        provider: Some("deepseek".into()),
        model: Some("deepseek-v4-pro-max".into()),
        body: json!({
            "messages": [{"role": "assistant"}],
            "reasoning_effort": "low",
            "extra_body": {"thinking": {"budget": 100}, "other": 2},
            "model_old": 1
        }),
    };
    assert_eq!(input.deepseek_alias(), Some(DeepSeekAlias::Max));
    let out = inject_reasoning_content(&input).unwrap().into_body();
    assert_eq!(out["model"], DEEPSEEK_V4_PRO);
    assert_eq!(out["reasoning_effort"], "max");
    assert_eq!(out["extra_body"]["thinking"]["type"], "enabled");
    assert_eq!(out["extra_body"]["thinking"]["budget"], 100);
    assert_eq!(out["extra_body"]["other"], 2);
    assert_eq!(out["model_old"], 1);
    assert_eq!(out["messages"][0]["reasoning_content"], PLACEHOLDER);

    let none = InjectInput {
        provider: Some("deepseek".into()),
        model: Some("deepseek-v4-pro-none".into()),
        body: json!({"reasoning_effort": "high", "extra_body": {"thinking": {"type": "enabled"}}}),
    };
    assert_eq!(none.deepseek_alias(), Some(DeepSeekAlias::None));
    let out = inject_reasoning_content(&none).unwrap().into_body();
    assert_eq!(out["extra_body"]["thinking"]["type"], "disabled");
    assert!(out.get("reasoning_effort").is_none());
}

#[test]
fn alias_requires_exact_provider_and_is_falsy_body_safe() {
    let input = InjectInput {
        provider: Some("DEEPSEEK".into()),
        model: Some("deepseek-v4-pro-max".into()),
        body: json!({}),
    };
    assert_eq!(input.deepseek_alias(), None);
    let input = InjectInput {
        provider: Some("deepseek".into()),
        model: Some("deepseek-v4-pro".into()),
        body: json!({"reasoning_effort": "max"}),
    };
    assert_eq!(
        inject_reasoning_content(&input).unwrap().into_body(),
        input.body
    );

    for falsy in [json!(null), json!(false), json!(0), json!("")] {
        let input = InjectInput {
            provider: Some("deepseek".into()),
            model: Some("deepseek-v4-pro-max".into()),
            body: falsy.clone(),
        };
        assert_eq!(inject_reasoning_content(&input).unwrap().into_body(), falsy);
    }
}

#[test]
fn from_value_rejects_non_object_arguments() {
    for bad in [Value::Null, json!(5), json!("x"), json!([]), json!(true)] {
        assert_eq!(InjectInput::from_value(&bad), None, "input {bad}");
    }
    let parsed = InjectInput::from_value(&json!({"provider": "deepseek"})).unwrap();
    assert_eq!(parsed.provider.as_deref(), Some("deepseek"));
    assert_eq!(parsed.model, None);
    assert_eq!(parsed.body, Value::Null);
}
