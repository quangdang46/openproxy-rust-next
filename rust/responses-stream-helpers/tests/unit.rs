//! Typed unit tests for the Responses-stream helpers.

use responsesstreamhelpers_rs::{
    is_openai_responses_terminal_event as terminal, openai_responses_event_name as event_name,
};
use serde_json::{Value, json};

#[test]
fn truthy_event_name_is_echoed_verbatim() {
    // Any truthy JSON value is returned unchanged — including non-strings.
    for name in [
        json!("response.created"),
        json!(true),
        json!(["a", 1]),
        json!({"a": "b"}),
        json!(1),
    ] {
        assert_eq!(event_name(&name, &Value::Null), Some(name.clone()));
    }
}

#[test]
fn falsy_event_name_falls_back_to_chunk_type() {
    let chunk = json!({"type": "response.output_text.delta", "delta": "hi"});
    for name in [Value::Null, json!(false), json!(0), json!("")] {
        assert_eq!(
            event_name(&name, &chunk),
            Some(json!("response.output_text.delta"))
        );
    }
}

#[test]
fn no_name_and_no_string_type_yields_none() {
    assert_eq!(event_name(&Value::Null, &Value::Null), None);
    assert_eq!(event_name(&json!(0), &json!("x")), None); // primitive chunk
    assert_eq!(event_name(&json!(""), &json!({"type": 5})), None); // non-string type
    assert_eq!(event_name(&json!(""), &json!({})), None);
}

#[test]
fn terminal_names_are_detected() {
    for name in [
        "response.completed",
        "response.done",
        "response.failed",
        "error",
    ] {
        assert!(terminal(&json!(name), &Value::Null), "name {name}");
    }
    // Same names arriving via chunk.type.
    let chunk = json!({"type": "response.completed"});
    assert!(terminal(&Value::Null, &chunk));
    // Non-terminal name.
    assert!(!terminal(&json!("response.created"), &Value::Null));
}

#[test]
fn terminal_status_in_chunk_response_is_detected() {
    for status in ["completed", "failed"] {
        let chunk = json!({"type": "response.output_text.delta", "response": {"status": status}});
        assert!(terminal(&Value::Null, &chunk), "status {status}");
    }
    // Other statuses / missing response are not terminal.
    assert!(!terminal(
        &Value::Null,
        &json!({"response": {"status": "in_progress"}})
    ));
    assert!(!terminal(&Value::Null, &json!({"response": {}})));
    assert!(!terminal(&Value::Null, &json!({"response": "completed"})));
    // A terminal name wins even when status says otherwise.
    assert!(terminal(
        &json!("error"),
        &json!({"response": {"status": "in_progress"}})
    ));
}

#[test]
fn non_string_event_name_falls_through_to_status() {
    // Truthy non-string event_name → name resolves to it (not a string),
    // so the name check misses and only the status check can fire.
    let chunk = json!({"response": {"status": "completed"}});
    assert!(terminal(&json!(true), &chunk));
    assert!(!terminal(&json!(true), &Value::Null));
}
