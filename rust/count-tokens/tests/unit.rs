//! Typed unit tests for `estimate_anthropic_input_tokens`.

use serde_json::json;
use count_tokens::estimate_anthropic_input_tokens;

#[test]
fn null_body_throws_like_js() {
    let err = estimate_anthropic_input_tokens(&json!(null)).unwrap_err();
    assert!(err.contains("Cannot read properties of null"), "{err}");
}

#[test]
fn empty_and_primitive_bodies_count_zero() {
    for body in [
        json!({}),
        json!({"a": "b"}),
        json!([]),
        json!("x"),
        json!(true),
        json!(0),
    ] {
        assert_eq!(estimate_anthropic_input_tokens(&body).unwrap(), 0, "{body}");
    }
}

#[test]
fn counts_system_tools_and_messages() {
    // "aaaa" = 4 chars → ceil(4/4) = 1; message content "bbbbbbbb" = 8 → +2.
    let body = json!({
        "system": "aaaa",
        "tools": [{"name": "t"}],
        "messages": [{"role": "user", "content": "bbbbbbbb"}]
    });
    // system 4 + tools ({"name":"t"} → key 4 + val 1 = 5... wait: object
    // sums key.length + countValueChars(value): "name"=4 + "t"=1 = 5)
    // + message content 8 = 17 chars → ceil(17/4) = 5.
    assert_eq!(estimate_anthropic_input_tokens(&body).unwrap(), 5);
}

#[test]
fn content_blocks_by_type() {
    let body = json!({
        "messages": [{
            "role": "assistant",
            "content": [
                {"type": "text", "text": "aaaa"},          // 4
                {"type": "tool_use", "name": "n", "input": {"x": "yy"}}, // 1 + (1+2)=4
                {"type": "thinking", "thinking": "bb"},     // 2
                {"type": "other", "v": "ccc"}               // whole block: key+val sums
            ]
        }]
    });
    let got = estimate_anthropic_input_tokens(&body).unwrap();
    // text 4 + tool_use (1 + ("x"=1 + "yy"=2 → 3)) = 4 + thinking 2 = 10,
    // plus "other" block: type(4)+"other"(5)=9? — countValueChars sums
    // key.length + value chars: "type"=4+"other"=5 → 9; "v"=1+"ccc"=3 → 3;
    // total 12. Grand total 22 → ceil(22/4)=6.
    assert_eq!(got, 6);
}

#[test]
fn utf16_lengths_count_astral_chars_twice() {
    // "😀" is 2 UTF-16 code units → 2 chars → ceil(2/4)=1.
    let body = json!({"system": "😀"});
    assert_eq!(estimate_anthropic_input_tokens(&body).unwrap(), 1);
}
