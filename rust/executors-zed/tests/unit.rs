//! Typed domain tests for the paths the small rust-anything corpus
//! under-covers: provider aliases/model inference, NDJSON framing and
//! status spreading.

use executors_zed::{
    UnwrapError, ZedLine, ZedProvider, ZedStatus, normalize_status, normalize_zed_provider,
    unwrap_zed_line,
};
use serde_json::{Value, json};

fn s(v: &str) -> Value {
    Value::String(v.into())
}

#[test]
fn explicit_provider_spellings_win_over_model() {
    for (value, expected) in [
        ("anthropic", ZedProvider::Anthropic),
        ("ANTHROPIC", ZedProvider::Anthropic),
        ("openai", ZedProvider::OpenAi),
        ("open_ai", ZedProvider::OpenAi),
        ("google", ZedProvider::Google),
        ("Gemini", ZedProvider::Google),
        ("xai", ZedProvider::XAi),
        ("x_ai", ZedProvider::XAi),
        ("x-ai", ZedProvider::XAi),
    ] {
        assert_eq!(
            normalize_zed_provider(Some(&s(value)), Some(&s("claude-3"))),
            expected,
            "provider {value}"
        );
    }
}

#[test]
fn model_inference_order_and_default() {
    assert_eq!(
        normalize_zed_provider(None, Some(&s("claude-sonnet-4"))),
        ZedProvider::Anthropic
    );
    assert_eq!(
        normalize_zed_provider(Some(&s("unknown")), Some(&s("gemini-2.5"))),
        ZedProvider::Google
    );
    assert_eq!(
        normalize_zed_provider(Some(&json!(0)), Some(&s("grok-4"))),
        ZedProvider::XAi
    );
    assert_eq!(
        normalize_zed_provider(Some(&s("unknown")), Some(&s("xai-model"))),
        ZedProvider::XAi
    );
    assert_eq!(
        normalize_zed_provider(Some(&Value::Null), Some(&Value::Null)),
        ZedProvider::OpenAi
    );
    assert_eq!(ZedProvider::XAi.to_value(), s("x_ai"));
}

#[test]
fn unwrap_line_framing() {
    assert_eq!(unwrap_zed_line(Some(&s(""))).unwrap(), None);
    assert_eq!(unwrap_zed_line(Some(&s("   \u{feff}\t"))).unwrap(), None);
    assert_eq!(unwrap_zed_line(Some(&s("\r"))).unwrap(), None);
    assert_eq!(
        unwrap_zed_line(Some(&s("data: [DONE]\r\n"))).unwrap(),
        Some(ZedLine::Done)
    );
    assert_eq!(
        unwrap_zed_line(Some(&s("data:{\"event\":{\"type\":\"x\"}}")))
            .unwrap()
            .unwrap()
            .to_value(),
        json!({"event": {"type": "x"}})
    );
    assert_eq!(
        unwrap_zed_line(Some(&s("{\"status\":{\"type\":\"failed\"}}")))
            .unwrap()
            .unwrap()
            .to_value(),
        json!({"status": {"type": "failed"}})
    );
    assert_eq!(
        unwrap_zed_line(Some(&s("{\"event\":null,\"status\":1}")))
            .unwrap()
            .unwrap()
            .to_value(),
        json!({"event": null})
    );
    assert_eq!(unwrap_zed_line(Some(&s("not json"))).unwrap(), None);
    assert_eq!(
        unwrap_zed_line(Some(&s("[1,2]")))
            .unwrap()
            .unwrap()
            .to_value(),
        json!({"event": [1, 2]})
    );
    // An event key inside a nested object does not count as own `event`.
    assert_eq!(
        unwrap_zed_line(Some(&s("{\"x\":{\"event\":1}}")))
            .unwrap()
            .unwrap()
            .to_value(),
        json!({"event": {"x": {"event": 1}}})
    );
}

#[test]
fn unwrap_line_rejects_non_strings() {
    assert_eq!(unwrap_zed_line(None), Err(UnwrapError::Undefined));
    assert_eq!(unwrap_zed_line(Some(&Value::Null)), Err(UnwrapError::Null));
    assert_eq!(
        unwrap_zed_line(Some(&json!(42))),
        Err(UnwrapError::NotAString)
    );
}

#[test]
fn status_string_and_falsy() {
    assert_eq!(normalize_status(&Value::Null), ZedStatus::None);
    assert_eq!(normalize_status(&json!(false)), ZedStatus::None);
    assert_eq!(normalize_status(&json!(0)), ZedStatus::None);
    assert_eq!(
        normalize_status(&s("stream_ended")),
        ZedStatus::Typed("stream_ended".into())
    );
    assert_eq!(
        normalize_status(&s("stream_ended")).to_value(),
        json!({"type": "stream_ended"})
    );
}

#[test]
fn status_object_spread_uses_first_js_key() {
    assert_eq!(
        normalize_status(&json!({"failed": {"message": "oops"}})).to_value(),
        json!({"type": "failed", "message": "oops"})
    );
    // Null has typeof "object"; spreading null yields no members.
    assert_eq!(
        normalize_status(&json!({"failed": null})).to_value(),
        json!({"type": "failed"})
    );
    // Non-object first value returns the object unchanged.
    assert_eq!(
        normalize_status(&json!({"a": 1, "b": {"x": 2}})).to_value(),
        json!({"a": 1, "b": {"x": 2}})
    );
    assert_eq!(normalize_status(&json!({})).to_value(), json!({}));
    // Integer-index keys precede insertion order.
    assert_eq!(
        normalize_status(&json!({"a": {"x": 1}, "10": {"y": 2}, "2": {"z": 3}})).to_value(),
        json!({"type": "2", "z": 3})
    );
    // Spread overrides `type` but keeps the first key's position.
    assert_eq!(
        normalize_status(&json!({"failed": {"type": "other", "code": 7}})).to_value(),
        json!({"type": "other", "code": 7})
    );
}

#[test]
fn status_array_first_key_is_index_zero() {
    assert_eq!(
        normalize_status(&json!([{"reason": "stop"}])).to_value(),
        json!({"type": "0", "reason": "stop"})
    );
    assert_eq!(normalize_status(&json!([])).to_value(), json!([]));
    assert_eq!(normalize_status(&json!([1, 2])).to_value(), json!([1, 2]));
}
