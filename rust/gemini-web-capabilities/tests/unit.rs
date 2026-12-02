//! Typed unit tests for the gemini-web request-contract guards.

use gemini_web_capabilities_rs::{
    UnsupportedControl, check_gemini_web_unsupported_controls, is_forcing_tool_choice,
    requests_thinking_budget,
};
use serde_json::{Value, json};

#[test]
fn forcing_tool_choice_strings() {
    for s in ["required", "any", " REQUIRED ", "Any", "\tany\n"] {
        assert!(is_forcing_tool_choice(&json!(s)), "{s:?} should force");
    }
    for s in ["auto", "none", "", "  ", "function", "tool", "requiredx", "\u{FEFF}any"] {
        // "\u{FEFF}any" trims FEFF (JS trim set) → "any" → forcing.
        let expected = s == "\u{FEFF}any";
        assert_eq!(
            is_forcing_tool_choice(&json!(s)),
            expected,
            "{s:?} forcing={expected}"
        );
    }
}

#[test]
fn forcing_tool_choice_objects() {
    assert!(is_forcing_tool_choice(&json!({"type": "function"})));
    assert!(is_forcing_tool_choice(&json!({"type": " Tool "})));
    assert!(is_forcing_tool_choice(&json!({"type": "any"})));
    assert!(!is_forcing_tool_choice(&json!({"type": "auto"})));
    assert!(!is_forcing_tool_choice(&json!({"type": "none"})));
    assert!(!is_forcing_tool_choice(&json!({"type": 1})));
    assert!(!is_forcing_tool_choice(&json!({"type": null})));
    assert!(!is_forcing_tool_choice(&json!({"type": {"nested": true}})));
    assert!(!is_forcing_tool_choice(&json!({"name": "foo"})));
    // Arrays are excluded by the `!Array.isArray` guard even though JS
    // typeof arrays is "object".
    assert!(!is_forcing_tool_choice(&json!(["required"])));
    assert!(!is_forcing_tool_choice(&json!([])));
}

#[test]
fn forcing_tool_choice_scalars() {
    for v in [
        Value::Null,
        json!(true),
        json!(false),
        json!(0),
        json!(1.5),
        json!({}),
    ] {
        assert!(!is_forcing_tool_choice(&v), "{v} should not force");
    }
}

#[test]
fn thinking_budget_effort() {
    // Fails closed: any recognized-or-not string other than none/minimal
    // requests budget.
    for s in ["low", "medium", "high", "auto", "bogus", "NONE "] {
        // "NONE " trims+lowercases → "none" → no budget.
        let expected = s != "NONE ";
        assert_eq!(
            requests_thinking_budget(&json!(s)),
            expected,
            "{s:?} budget={expected}"
        );
    }
    for s in ["none", "minimal", " None ", "MINIMAL", ""] {
        assert!(!requests_thinking_budget(&json!(s)), "{s:?}");
    }
    // Non-strings never request budget.
    for v in [
        Value::Null,
        json!(true),
        json!(42),
        json!({"effort": "high"}),
        json!([]),
    ] {
        assert!(!requests_thinking_budget(&v), "{v}");
    }
}

#[test]
fn check_body_violations() {
    // reasoning_effort checked before tool_choice.
    let both = check_gemini_web_unsupported_controls(
        &json!({"reasoning_effort": "high", "tool_choice": "required"}),
    )
    .unwrap();
    assert_eq!(both.param, "reasoning_effort");
    assert!(both.message.contains("reasoning_effort"));

    let tc = check_gemini_web_unsupported_controls(&json!({"tool_choice": "required"})).unwrap();
    assert_eq!(tc.param, "tool_choice");
    assert!(tc.message.contains("forced tool call"));

    // Servable bodies.
    for body in [
        json!({}),
        json!({"reasoning_effort": "none", "tool_choice": "auto"}),
        json!({"reasoning_effort": "minimal", "tool_choice": "none"}),
        json!({"reasoning_effort": 3, "tool_choice": {"type": "auto"}}),
        json!({"tools": [{"type": "function"}]}),
        json!([]),
        json!(["reasoning_effort"]),
    ] {
        assert_eq!(check_gemini_web_unsupported_controls(&body), None, "{body}");
    }
    // Non-object bodies.
    for body in [
        Value::Null,
        json!("reasoning_effort"),
        json!(true),
        json!(0),
    ] {
        assert_eq!(check_gemini_web_unsupported_controls(&body), None, "{body}");
    }
}

#[test]
fn violation_messages_are_fixed_literals() {
    let a = check_gemini_web_unsupported_controls(&json!({"reasoning_effort": "x"})).unwrap();
    let b = check_gemini_web_unsupported_controls(&json!({"reasoning_effort": "y"})).unwrap();
    assert_eq!(a, b);
    assert!(matches!(a, UnsupportedControl { param: "reasoning_effort", .. }));
}
