//! Typed unit tests for the OpenAI → CommandCode
//! request translator (`open-sse/translator/request/openai-to-commandcode.js`).

use openai_to_commandcode::openai_to_command_code_request;
use serde_json::json;

#[test]
fn minimal_request_shape() {
    // Recorded smallest ok:
    // ("m", {"messages":[]}, true, null,
    //  {"now":0,"uuid":"u","cwd":"/x","platform":"linux"})
    let out = openai_to_command_code_request(
        &json!("m"),
        &json!({"messages": []}),
        &json!(true),
        &json!(null),
        &json!({"now": 0, "uuid": "u", "cwd": "/x", "platform": "linux"}),
    )
    .unwrap();
    assert_eq!(out["threadId"], json!("u"));
    assert_eq!(out["config"]["workingDir"], json!("/x"));
    assert_eq!(out["config"]["environment"], json!("linux"));
    assert_eq!(out["params"]["model"], json!("m"));
}

#[test]
fn invalid_time_value_errors() {
    // Recorded: ({}, "x", 0, {"a":"b"}, {"a":"b"}) -> "Invalid time value".
    let out = openai_to_command_code_request(
        &json!({}),
        &json!("x"),
        &json!(0),
        &json!({"a": "b"}),
        &json!({"a": "b"}),
    );
    assert!(out.is_err());
}
