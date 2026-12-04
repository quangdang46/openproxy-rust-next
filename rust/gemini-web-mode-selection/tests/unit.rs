//! Typed unit tests for `resolve_gemini_model_mode` and
//! `describe_mode_selection_failure` covering the semantics of
//! `open-sse/executors/gemini-web/modeSelection.js`.

use gemini_web_mode_selection_rs::{
    GeminiModelMode, IndicatorPattern, ModelModeDescriptor, describe_mode_selection_failure,
    resolve_gemini_model_mode,
};
use serde_json::json;

#[test]
fn resolves_known_modes() {
    assert_eq!(
        resolve_gemini_model_mode("gemini-3.1-pro"),
        GeminiModelMode::Descriptor(ModelModeDescriptor {
            id: "gemini-3.1-pro",
            is_default: true,
            toggle_selector: None,
            active_indicator_selector: None,
            expected_indicator_pattern: None,
        })
    );
    match resolve_gemini_model_mode("gemini-3.7-flash") {
        GeminiModelMode::Descriptor(d) => {
            assert_eq!(d.id, "gemini-3.7-flash");
            assert!(!d.is_default);
            assert!(d.toggle_selector.is_some());
            assert_eq!(
                d.expected_indicator_pattern,
                Some(IndicatorPattern {
                    source: "\\bflash\\b(?!.*\\blite\\b)",
                    flags: "i",
                })
            );
        }
        other => panic!("expected descriptor, got {other:?}"),
    }
    match resolve_gemini_model_mode("gemini-3.1-flash-lite") {
        GeminiModelMode::Descriptor(d) => {
            assert_eq!(
                d.expected_indicator_pattern.map(|p| p.source),
                Some("flash.*\\blite\\b")
            );
        }
        other => panic!("expected descriptor, got {other:?}"),
    }
}

#[test]
fn prototype_chain_keys_are_not_modes() {
    for key in [
        "toString",
        "constructor",
        "hasOwnProperty",
        "valueOf",
        "toLocaleString",
        "isPrototypeOf",
        "__defineGetter__",
        "propertyIsEnumerable",
    ] {
        assert_eq!(
            resolve_gemini_model_mode(key),
            GeminiModelMode::PrototypeMember(key),
            "{key}"
        );
    }
    assert_eq!(
        resolve_gemini_model_mode("__proto__"),
        GeminiModelMode::PrototypeMember("__proto__")
    );
}

#[test]
fn unknown_keys_are_missing() {
    for key in ["", "gemini-2.5-pro", "FLASH", "toString ", "hasownproperty"] {
        assert_eq!(
            resolve_gemini_model_mode(key),
            GeminiModelMode::Missing,
            "{key}"
        );
    }
}

#[test]
fn to_value_wire_shape() {
    assert_eq!(resolve_gemini_model_mode("nope").to_value(), json!(null));
    assert_eq!(
        resolve_gemini_model_mode("toString").to_value(),
        json!({"$function": "toString"})
    );
    assert_eq!(
        resolve_gemini_model_mode("__proto__").to_value(),
        json!({})
    );
    assert_eq!(
        resolve_gemini_model_mode("gemini-3.1-pro").to_value(),
        json!({"id": "gemini-3.1-pro", "isDefault": true})
    );
}

fn msg(label: &str, detail: &str) -> String {
    format!(
        "Model provider \"gemini-web\" could not verify that \"{label}\" is actually active in the Gemini web UI ({detail}). Rather than silently answering under a model/mode label that may not be accurate, the request was rejected with \"unsupported_control_for_provider\"."
    )
}

#[test]
fn describe_uses_reason_detail() {
    assert_eq!(
        describe_mode_selection_failure(&json!("gemini-3.1-pro"), "unknown_model").unwrap(),
        msg(
            "gemini-3.1-pro",
            "it is not one of the advertised, selectable gweb models"
        )
    );
    assert_eq!(
        describe_mode_selection_failure(&json!("x"), "control_not_found").unwrap(),
        msg("x", "the Gemini UI control used to switch modes was not found")
    );
    assert_eq!(
        describe_mode_selection_failure(&json!("x"), "indicator_not_found").unwrap(),
        msg(
            "x",
            "the active-mode indicator used to confirm the switch was not found"
        )
    );
    assert_eq!(
        describe_mode_selection_failure(&json!("x"), "indicator_mismatch").unwrap(),
        msg(
            "x",
            "the active-mode indicator did not confirm the switch after attempting it"
        )
    );
}

#[test]
fn describe_fallback_for_empty_and_unknown_reasons() {
    for reason in ["", "bogus", " ", "UNKNOWN_MODEL"] {
        assert_eq!(
            describe_mode_selection_failure(&json!("lbl"), reason).unwrap(),
            msg("lbl", "the switch could not be verified"),
            "reason={reason:?}"
        );
    }
}

#[test]
fn describe_reason_prototype_members() {
    // `REASON_DETAIL["toString"]` resolves to the inherited function.
    assert_eq!(
        describe_mode_selection_failure(&json!("lbl"), "toString").unwrap(),
        msg("lbl", "function toString() { [native code] }")
    );
    // `"constructor"` stringifies as `Object`.
    assert_eq!(
        describe_mode_selection_failure(&json!("lbl"), "constructor").unwrap(),
        msg("lbl", "function Object() { [native code] }")
    );
    // `"__proto__"` resolves to `Object.prototype` → "[object Object]".
    assert_eq!(
        describe_mode_selection_failure(&json!("lbl"), "__proto__").unwrap(),
        msg("lbl", "[object Object]")
    );
}

#[test]
fn describe_control_label_to_string() {
    assert_eq!(
        describe_mode_selection_failure(&json!(42), "").unwrap(),
        msg("42", "the switch could not be verified")
    );
    assert_eq!(
        describe_mode_selection_failure(&json!(1.5), "").unwrap(),
        msg("1.5", "the switch could not be verified")
    );
    assert_eq!(
        describe_mode_selection_failure(&json!(true), "").unwrap(),
        msg("true", "the switch could not be verified")
    );
    assert_eq!(
        describe_mode_selection_failure(&json!(null), "").unwrap(),
        msg("null", "the switch could not be verified")
    );
    assert_eq!(
        describe_mode_selection_failure(&json!(["a", 1, null]), "").unwrap(),
        msg("a,1,", "the switch could not be verified")
    );
    assert_eq!(
        describe_mode_selection_failure(&json!({"k": 1}), "").unwrap(),
        msg("[object Object]", "the switch could not be verified")
    );
    // Own `valueOf` only → still "[object Object]" (inherited toString wins).
    assert_eq!(
        describe_mode_selection_failure(&json!({"valueOf": 1}), "").unwrap(),
        msg("[object Object]", "the switch could not be verified")
    );
}

#[test]
fn describe_control_label_type_error() {
    // Own non-callable `toString` → OrdinaryToPrimitive falls through to
    // `valueOf` returning `this` → V8 TypeError.
    let err = describe_mode_selection_failure(&json!({"toString": 1}), "").unwrap_err();
    assert_eq!(err, "Cannot convert object to primitive value");
    let err = describe_mode_selection_failure(&json!({"toString": null, "valueOf": 2}), "")
        .unwrap_err();
    assert_eq!(err, "Cannot convert object to primitive value");
    // Nested inside an array the error propagates too.
    let err = describe_mode_selection_failure(&json!([{"toString": 1}]), "").unwrap_err();
    assert_eq!(err, "Cannot convert object to primitive value");
}
