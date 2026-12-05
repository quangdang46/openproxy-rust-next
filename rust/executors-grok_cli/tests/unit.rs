//! Typed unit tests for `count_grok_cli_user_turns`,
//! `normalize_grok_cli_effort` and `normalize_grok_cli_input`, covering
//! the semantics of `open-sse/executors/grok-cli.js`.

use executors_grok_cli::{
    count_grok_cli_user_turns, normalize_grok_cli_effort, normalize_grok_cli_input,
};
use serde_json::json;

// ─── countGrokCliUserTurns ─────────────────────────────────────────────

#[test]
fn non_array_returns_one() {
    assert_eq!(count_grok_cli_user_turns(&json!(null)), 1);
    assert_eq!(count_grok_cli_user_turns(&json!(0)), 1);
    assert_eq!(count_grok_cli_user_turns(&json!({})), 1);
    assert_eq!(count_grok_cli_user_turns(&json!("x")), 1);
}

#[test]
fn counts_user_roles_and_skips_non_message_types() {
    let input = json!([
        {"type": "message", "role": "user"},
        {"type": "message", "role": "assistant"},
        {"role": "user"},               // absent type → counts
        {"type": "", "role": "user"},   // empty type → counts
        {"type": "reasoning", "role": "user"}, // non-message type → skip
        {"type": "message", "role": "User"},   // case-sensitive → skip
        "not an object",
        42,
        null,
        [{"role": "user"}],             // array item → skip
        {"type": 7, "role": "user"},    // non-string type → counts
    ]);
    // users: idx0,2,3,10 → 4
    assert_eq!(count_grok_cli_user_turns(&input), 4);
}

#[test]
fn empty_and_no_users_clamp_to_one() {
    assert_eq!(count_grok_cli_user_turns(&json!([])), 1);
    assert_eq!(
        count_grok_cli_user_turns(&json!([{"role": "assistant"}])),
        1
    );
}

// ─── normalizeGrokCliEffort ────────────────────────────────────────────

#[test]
fn effort_mapping() {
    assert_eq!(normalize_grok_cli_effort(&json!("max")), "xhigh");
    assert_eq!(normalize_grok_cli_effort(&json!(" MAX ")), "xhigh");
    assert_eq!(normalize_grok_cli_effort(&json!("low")), "low");
    assert_eq!(normalize_grok_cli_effort(&json!("Medium")), "medium");
    assert_eq!(normalize_grok_cli_effort(&json!("HIGH")), "high");
    assert_eq!(normalize_grok_cli_effort(&json!("xhigh")), "xhigh");
    assert_eq!(normalize_grok_cli_effort(&json!("bogus")), "high");
    assert_eq!(normalize_grok_cli_effort(&json!("")), "high");
    assert_eq!(normalize_grok_cli_effort(&json!(null)), "high");
    assert_eq!(normalize_grok_cli_effort(&json!(3)), "high");
    assert_eq!(normalize_grok_cli_effort(&json!(true)), "high");
}

#[test]
fn effort_trims_js_whitespace_including_feff() {
    assert_eq!(normalize_grok_cli_effort(&json!("\u{feff} high \u{00a0}")), "high");
    assert_eq!(normalize_grok_cli_effort(&json!("\t\nlow\u{3000}")), "low");
}

// ─── normalizeGrokCliInput ─────────────────────────────────────────────

#[test]
fn non_object_and_non_array_input_passthrough() {
    assert_eq!(normalize_grok_cli_input(&json!(0)).unwrap(), json!(0));
    assert_eq!(normalize_grok_cli_input(&json!(null)).unwrap(), json!(null));
    assert_eq!(
        normalize_grok_cli_input(&json!({"input": "nope"})).unwrap(),
        json!({"input": "nope"})
    );
    assert_eq!(normalize_grok_cli_input(&json!({})).unwrap(), json!({}));
}

#[test]
fn strips_metadata_passthrough_key() {
    let body = json!({"input": [
        {"type": "message", "role": "user", "internal_chat_message_metadata_passthrough": {"x": 1}}
    ]});
    let out = normalize_grok_cli_input(&body).unwrap();
    assert_eq!(
        out["input"][0],
        json!({"type": "message", "role": "user"})
    );
    // input argument is NOT mutated (typed-API divergence).
    assert!(body["input"][0].get("internal_chat_message_metadata_passthrough").is_some());
}

#[test]
fn reasoning_requires_native_id_and_string_encrypted_content() {
    let body = json!({"input": [
        {"type": "reasoning", "id": "rs_12345678-1234-1234-1234-123456789abc", "encrypted_content": "abc"},
        {"type": "reasoning", "id": "custom-id", "encrypted_content": "abc"},
        {"type": "reasoning", "id": "msg_12345678-1234-1234-1234-123456789abc"},
        {"type": "reasoning", "id": "fc_12345678-1234-1234-1234-123456789abc", "encrypted_content": 5},
    ]});
    let out = normalize_grok_cli_input(&body).unwrap();
    // only the first survives (native rs_ id + string encrypted_content)
    let arr = out["input"].as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["id"], "rs_12345678-1234-1234-1234-123456789abc");
}

#[test]
fn custom_tool_call_becomes_function_call() {
    let body = json!({"input": [
        {"type": "custom_tool_call", "call_id": "c1", "name": "  run  ", "input": {"cmd": "ls"}}
    ]});
    let out = normalize_grok_cli_input(&body).unwrap();
    let item = &out["input"][0];
    assert_eq!(item["type"], "function_call");
    assert_eq!(item["call_id"], "c1");
    assert_eq!(item["name"], "run");
    // arguments = JSON.stringify({input: stringify(output)})
    // stringify({"cmd":"ls"}) = "{\"cmd\":\"ls\"}" → quoted again as a string
    assert_eq!(item["arguments"], "{\"input\":\"{\\\"cmd\\\":\\\"ls\\\"}\"}");
}

#[test]
fn custom_tool_call_string_input_passes_through() {
    let body = json!({"input": [
        {"type": "custom_tool_call", "id": "c9", "name": "t", "arguments": "raw-args"}
    ]});
    let out = normalize_grok_cli_input(&body).unwrap();
    let item = &out["input"][0];
    assert_eq!(item["call_id"], "c9"); // falls back to id
    assert_eq!(item["arguments"], "{\"input\":\"raw-args\"}");
}

#[test]
fn function_call_output_requires_matching_call_id() {
    let body = json!({"input": [
        {"type": "function_call", "call_id": "a", "name": "f", "arguments": "{}"},
        {"type": "function_call_output", "call_id": "a", "output": {"r": 1}},
        {"type": "function_call_output", "call_id": "orphan", "output": "x"},
        {"type": "custom_tool_call_output", "call_id": "a", "output": "done"},
    ]});
    let out = normalize_grok_cli_input(&body).unwrap();
    let arr = out["input"].as_array().unwrap();
    // function_call + matching fco (a) + custom→fco (a). orphan dropped.
    assert_eq!(arr.len(), 3);
    assert_eq!(arr[0]["type"], "function_call");
    assert_eq!(arr[1]["type"], "function_call_output");
    assert_eq!(arr[1]["output"], "{\"r\":1}");
    assert_eq!(arr[2]["type"], "function_call_output");
    assert_eq!(arr[2]["output"], "done");
}

#[test]
fn function_call_normalizes_fields() {
    let body = json!({"input": [
        {"type": "function_call", "id": "fc_12345678-1234-1234-1234-123456789abc",
         "call_id": "k1", "name": "tool", "arguments": {"x": 1}, "status": "completed"}
    ]});
    let out = normalize_grok_cli_input(&body).unwrap();
    let item = &out["input"][0];
    assert_eq!(item["type"], "function_call");
    assert_eq!(item["id"], "fc_12345678-1234-1234-1234-123456789abc");
    assert_eq!(item["call_id"], "k1");
    assert_eq!(item["name"], "tool");
    assert_eq!(item["arguments"], "{\"x\":1}");
    assert_eq!(item["status"], "completed");
}

#[test]
fn falsy_items_dropped_and_passthrough_types_kept() {
    let body = json!({"input": [
        0,
        "",
        null,
        {"type": "message", "role": "user", "content": "hi"},
        {"type": "reasoning", "id": "bad"},
    ]});
    let out = normalize_grok_cli_input(&body).unwrap();
    let arr = out["input"].as_array().unwrap();
    // 0, "", null dropped by filter(Boolean); bad reasoning → null → dropped;
    // message kept.
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["type"], "message");
}
