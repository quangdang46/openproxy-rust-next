//! Domain unit tests for the Responses API format helpers.

use responsesapi_rs::{
    MAX_RESPONSES_CALL_ID_LEN, clamp_responses_call_id, coerce_responses_arguments,
    coerce_responses_output, convert_responses_api_format, normalize_responses_input,
};
use serde_json::{Value, json};

#[test]
fn normalize_string_wraps_message() {
    let out = normalize_responses_input(&json!("hello")).unwrap();
    assert_eq!(
        out,
        json!([{"type":"message","role":"user","content":[{"type":"input_text","text":"hello"}]}])
    );
}

#[test]
fn normalize_blank_string_uses_placeholder() {
    let out = normalize_responses_input(&json!("   \n\t ")).unwrap();
    assert_eq!(
        out[0]["content"][0]["text"],
        json!("...")
    );
    // non-blank keeps original (untrimmed)
    let out = normalize_responses_input(&json!("  hi  ")).unwrap();
    assert_eq!(out[0]["content"][0]["text"], json!("  hi  "));
}

#[test]
fn normalize_empty_array_gets_placeholder_nonempty_passes() {
    let out = normalize_responses_input(&json!([])).unwrap();
    assert_eq!(out.as_array().unwrap().len(), 1);
    assert_eq!(out[0]["content"][0]["text"], json!("..."));

    let input = json!([{"type":"message","role":"user","content":[]}]);
    assert_eq!(normalize_responses_input(&input), Some(input));
}

#[test]
fn normalize_other_types_return_none() {
    for v in [json!(0), json!(true), json!(null), json!({}), json!([1])] {
        // [1] is a non-empty array → passes through; adjust expectation
        if v == json!([1]) {
            assert_eq!(normalize_responses_input(&v), Some(v));
        } else {
            assert_eq!(normalize_responses_input(&v), None, "{v}");
        }
    }
}

#[test]
fn clamp_truncates_long_ids_by_utf16_units() {
    let long = "a".repeat(MAX_RESPONSES_CALL_ID_LEN + 10);
    let out = clamp_responses_call_id(&json!(long), 1700000000000.0);
    assert_eq!(out.chars().count(), MAX_RESPONSES_CALL_ID_LEN);

    // exactly at limit passes through
    let exact = "b".repeat(MAX_RESPONSES_CALL_ID_LEN);
    assert_eq!(
        clamp_responses_call_id(&json!(exact), 1.0),
        exact
    );
    // astral chars count as 2 UTF-16 units
    let emoji = "😀".repeat(40); // 80 units > 64
    let out = clamp_responses_call_id(&json!(emoji), 1.0);
    assert_eq!(out.encode_utf16().count(), MAX_RESPONSES_CALL_ID_LEN);
}

#[test]
fn clamp_fallback_ids_use_now_and_sequence() {
    let a = clamp_responses_call_id(&json!(null), 1700000000000.0);
    let b = clamp_responses_call_id(&json!(""), 1700000000000.0);
    let c = clamp_responses_call_id(&json!(42), 1700000000000.0);
    assert!(a.starts_with("call_1700000000000_"), "{a}");
    assert!(b.starts_with("call_1700000000000_"), "{b}");
    assert!(c.starts_with("call_1700000000000_"), "{c}");
    // sequence keeps same-ms ids unique
    let nums: Vec<u64> = [a, b, c]
        .iter()
        .map(|s| s.rsplit('_').next().unwrap().parse().unwrap())
        .collect();
    assert!(nums[0] < nums[1] && nums[1] < nums[2]);
}

#[test]
fn coerce_arguments_cases() {
    assert_eq!(coerce_responses_arguments(&json!(null)), json!("{}"));
    assert_eq!(coerce_responses_arguments(&json!("")), json!("{}"));
    assert_eq!(coerce_responses_arguments(&json!("x")), json!("{}")); // invalid JSON
    assert_eq!(
        coerce_responses_arguments(&json!("{\"a\":1}")),
        json!("{\"a\":1}") // valid JSON string passes through
    );
    assert_eq!(
        coerce_responses_arguments(&json!({"a":{"b":"c"}})),
        json!("{\"a\":{\"b\":\"c\"}}")
    );
    assert_eq!(coerce_responses_arguments(&json!(0)), json!("0"));
    assert_eq!(coerce_responses_arguments(&json!([])), json!("[]"));
}

#[test]
fn coerce_arguments_js_key_order() {
    // integer-index keys sort first numerically, then insertion order
    let v = json!({"b":1,"10":2,"2":3,"a":4});
    assert_eq!(
        coerce_responses_arguments(&v),
        json!("{\"2\":3,\"10\":2,\"b\":1,\"a\":4}")
    );
}

#[test]
fn coerce_output_cases() {
    assert_eq!(coerce_responses_output(&json!("x")), json!("x"));
    assert_eq!(coerce_responses_output(&json!(null)), json!(""));
    assert_eq!(coerce_responses_output(&json!([])), json!(""));
    assert_eq!(coerce_responses_output(&json!(["a",1])), json!("\"a\"1"));
    assert_eq!(coerce_responses_output(&json!([3,1,2])), json!("312"));
    assert_eq!(coerce_responses_output(&json!({})), json!("{}"));
    assert_eq!(coerce_responses_output(&json!(true)), json!("true"));
    // array elements prefer .text; null/missing text → JSON.stringify(c)
    assert_eq!(
        coerce_responses_output(&json!([{"text":"hi"},{"text":null},{"x":1}])),
        json!("hi{\"text\":null}{\"x\":1}")
    );
}

#[test]
fn convert_passthrough_without_input() {
    for v in [
        json!(null),
        json!(0),
        json!(true),
        json!([]),
        json!("x"),
        json!({}),
        json!({"a":"b"}),
        json!({"input": null}),
        json!({"input": ""}),
        json!({"input": false}),
        json!({"input": 0}),
    ] {
        if v.is_null() {
            // body null → JS TypeError
            assert!(convert_responses_api_format(&v).is_err());
        } else {
            assert_eq!(convert_responses_api_format(&v).unwrap(), v);
        }
    }
}

#[test]
fn convert_groups_tool_calls_and_results() {
    let body = json!({
        "model": "m",
        "instructions": "be nice",
        "input": [
            {"type":"message","role":"user","content":[{"type":"input_text","text":"hi"}]},
            {"type":"function_call","name":"f","arguments":"{}","call_id":"c1"},
            {"type":"function_call","name":"g","arguments":"[]","call_id":"c2"},
            {"type":"function_call_output","call_id":"c1","output":{"ok":true}},
            {"type":"function_call_output","call_id":"c2","output":"done"},
            {"type":"reasoning","summary":"..."},
            {"type":"message","role":"assistant","content":[{"type":"output_text","text":"yo"}]}
        ]
    });
    let out = convert_responses_api_format(&body).unwrap();
    let msgs = out["messages"].as_array().unwrap();
    // system + user + assistant(tool_calls) + tool + tool + assistant
    assert_eq!(msgs.len(), 6);
    assert_eq!(msgs[0], json!({"role":"system","content":"be nice"}));
    assert_eq!(msgs[1]["role"], json!("user"));
    assert_eq!(msgs[1]["content"][0]["type"], json!("text"));
    assert_eq!(msgs[2]["role"], json!("assistant"));
    assert_eq!(msgs[2]["content"], json!(null));
    let calls = msgs[2]["tool_calls"].as_array().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0]["id"], json!("c1"));
    assert_eq!(calls[0]["function"]["name"], json!("f"));
    assert_eq!(calls[1]["id"], json!("c2"));
    assert_eq!(msgs[3]["role"], json!("tool"));
    assert_eq!(msgs[3]["tool_call_id"], json!("c1"));
    assert_eq!(msgs[3]["content"], json!("{\"ok\":true}"));
    assert_eq!(msgs[4]["content"], json!("done"));
    assert_eq!(msgs[5]["role"], json!("assistant"));
    // Responses-only fields removed
    for k in ["input","instructions","include","prompt_cache_key","store","reasoning"] {
        assert!(out.get(k).is_none(), "{k} should be deleted");
    }
    assert_eq!(out["model"], json!("m"));
}

#[test]
fn convert_skips_nameless_tool_calls() {
    let body = json!({
        "input": [
            {"type":"function_call","name":"  ","call_id":"c1"},
            {"type":"function_call","name":5,"call_id":"c2"},
            {"type":"function_call","name":"ok","call_id":"c3","arguments":null}
        ]
    });
    let out = convert_responses_api_format(&body).unwrap();
    let msgs = out["messages"].as_array().unwrap();
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0]["tool_calls"].as_array().unwrap().len(), 1);
    assert_eq!(msgs[0]["tool_calls"][0]["id"], json!("c3"));
}

#[test]
fn convert_image_and_text_content_mapping() {
    let body = json!({
        "input": [{
            "type":"message","role":"user",
            "content":[
                {"type":"input_text","text":"look"},
                {"type":"input_image","image_url":"http://x","detail":"high"},
                {"type":"input_image","file_id":"f1"},
                {"type":"weird","keep":true},
                "passthrough"
            ]
        }]
    });
    let out = convert_responses_api_format(&body).unwrap();
    let content = out["messages"][0]["content"].as_array().unwrap();
    assert_eq!(content[0], json!({"type":"text","text":"look"}));
    assert_eq!(
        content[1],
        json!({"type":"image_url","image_url":{"url":"http://x","detail":"high"}})
    );
    assert_eq!(
        content[2],
        json!({"type":"image_url","image_url":{"url":"f1","detail":"auto"}})
    );
    assert_eq!(content[3], json!({"type":"weird","keep":true}));
    assert_eq!(content[4], json!("passthrough"));
}

#[test]
fn convert_role_fallback_and_empty_input_placeholder() {
    // item without `type` but with `role` → treated as message
    let body = json!({"input":[{"role":"user","content":"raw"}]});
    let out = convert_responses_api_format(&body).unwrap();
    assert_eq!(out["messages"][0]["role"], json!("user"));
    assert_eq!(out["messages"][0]["content"], json!("raw"));

    // empty input[] → placeholder message (input_text mapped to text)
    let body = json!({"input":[]});
    let out = convert_responses_api_format(&body).unwrap();
    assert_eq!(out["messages"][0]["content"][0]["type"], json!("text"));
    assert_eq!(out["messages"][0]["content"][0]["text"], json!("..."));
}

#[test]
fn convert_null_item_throws() {
    let body = json!({"input":[null]});
    let err = convert_responses_api_format(&body).unwrap_err();
    assert!(err.contains("null"), "{err}");
}
