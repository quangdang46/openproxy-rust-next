//! Typed unit tests for `is_agent_capable_request`,
//! `encode_kv_client_message` and `tail_only_cursor_messages` covering
//! the semantics of `open-sse/executors/cursor.js`.

use executors_cursor::{
    encode_kv_client_message, is_agent_capable_request, tail_only_cursor_messages,
};
use serde_json::json;

// ─── isAgentCapableRequest ─────────────────────────────────────────────

#[test]
fn agent_capable_requires_messages_array() {
    assert!(!is_agent_capable_request(&json!(null)));
    assert!(!is_agent_capable_request(&json!({})));
    assert!(!is_agent_capable_request(&json!({"messages": "x"})));
    assert!(!is_agent_capable_request(&json!({"messages": []})));
}

#[test]
fn agent_capable_text_only() {
    assert!(is_agent_capable_request(&json!({"messages": [
        {"role": "user", "content": "hi"},
        {"role": "assistant", "content": [{"type": "text", "text": "a"}]},
        {"role": "user"},
        {"role": "user", "content": null},
        {"role": "user", "content": [{"type": "text"}, "raw string", null, 0]},
    ]})));
    // non-text part / non-string non-array content → false
    assert!(!is_agent_capable_request(&json!({"messages": [
        {"role": "user", "content": [{"type": "image", "url": "x"}]}
    ]})));
    assert!(!is_agent_capable_request(&json!({"messages": [
        {"role": "user", "content": 42}
    ]})));
    assert!(!is_agent_capable_request(&json!({"messages": [
        {"role": "user", "content": [{"type": "text"}, {"type": "tool_use"}]}
    ]})));
    // part.type on a primitive is undefined → not "text", but a string
    // part passes via `typeof part === "string"`.
    assert!(is_agent_capable_request(&json!({"messages": [
        {"role": "user", "content": ["just a string"]}
    ]})));
}

// ─── encodeKvClientMessage ─────────────────────────────────────────────

#[test]
fn frame_layout() {
    // kvId truthy → field 1 varint; payload via resultField; empty
    // metadata → no field 4.
    let frame = encode_kv_client_message(&json!(7), &json!(1), &json!("hi"), &json!(null));
    // inner = field1 varint(7): 0x08,7 ; field1 LEN "hi": 0x0A,2,'h','i'
    // → 6 bytes; agentMessage field3 LEN wraps inner; frame = 0x00 + BE32 len + payload
    assert_eq!(frame[0], 0);
    let n = u32::from_be_bytes([frame[1], frame[2], frame[3], frame[4]]) as usize;
    assert_eq!(n, frame.len() - 5);
    assert_eq!(&frame[5..], &[0x1A, 6, 0x08, 0x07, 0x0A, 0x02, b'h', b'i']);
}

#[test]
fn falsy_kv_id_omitted_and_empty_payload() {
    let frame = encode_kv_client_message(&json!(0), &json!(2), &json!(null), &json!({}));
    // no field1; field2 LEN empty: tag=0x12,len=0 → inner=[0x12,0x00]
    // agent field3: tag=0x1A len=2 + inner
    assert_eq!(&frame[5..], &[0x1A, 0x02, 0x12, 0x00]);
}

#[test]
fn metadata_emitted_when_truthy_with_length() {
    let frame = encode_kv_client_message(
        &json!(""),
        &json!(1),
        &json!("x"),
        &json!({"length": 3}),
    );
    // metadata object → LEN with empty data (no $bytes in JSON domain)
    assert!(frame.windows(2).any(|w| w == [0x22, 0x00]), "{frame:?}");
    // metadata without length → omitted
    let frame2 = encode_kv_client_message(
        &json!(""),
        &json!(1),
        &json!("x"),
        &json!({"foo": 1}),
    );
    assert!(!frame2.windows(2).any(|w| w == [0x22, 0x00]), "{frame2:?}");
}

#[test]
fn string_payload_encodes_utf8() {
    let frame = encode_kv_client_message(&json!(null), &json!(1), &json!("héllo"), &json!(null));
    // "héllo" UTF-8 = 6 bytes
    assert!(frame.windows(6).any(|w| w == "héllo".as_bytes()), "{frame:?}");
}

// ─── tailOnlyCursorMessages ────────────────────────────────────────────

#[test]
fn non_array_passthrough() {
    assert_eq!(tail_only_cursor_messages(&json!(null)), json!([]));
    assert_eq!(tail_only_cursor_messages(&json!(0)), json!([]));
    assert_eq!(tail_only_cursor_messages(&json!("x")), json!("x"));
    assert_eq!(tail_only_cursor_messages(&json!({})), json!({}));
    assert_eq!(tail_only_cursor_messages(&json!([])), json!([]));
}

#[test]
fn keeps_system_without_marker_and_trims_to_last_turn() {
    let msgs = json!([
        {"role": "system", "content": "be nice"},
        {"role": "system", "content": "[9router] already noted"},
        {"role": "user", "content": "q1"},
        {"role": "assistant", "content": "a1"},
        {"role": "user", "content": "q2"},
        {"role": "assistant", "content": "a2"},
    ]);
    let out = tail_only_cursor_messages(&msgs);
    let arr = out.as_array().unwrap();
    // system "be nice" kept; marked system dropped; note inserted;
    // anchor = last user (q2, idx in chat) → tail includes q2+a2 only.
    assert_eq!(arr[0]["content"], "be nice");
    assert!(arr[1]["content"].as_str().unwrap().contains("6 messages trimmed"));
    // anchor = last user (q2); preceding assistant (a1) is included, so
    // tail = [a1, q2, a2].
    assert_eq!(arr[2]["content"], "a1");
    assert_eq!(arr[3]["content"], "q2");
    assert_eq!(arr[4]["content"], "a2");
    assert_eq!(arr.len(), 5);
}

#[test]
fn assistant_before_anchor_is_included() {
    let msgs = json!([
        {"role": "user", "content": "q1"},
        {"role": "assistant", "content": "a1"},
        {"role": "tool", "content": "t1"},
        {"role": "assistant", "content": "a2"},
    ]);
    let out = tail_only_cursor_messages(&msgs);
    let arr = out.as_array().unwrap();
    // anchor = tool (last user|tool) at chat idx 2; chat[1] is assistant
    // → tail_start = 1 → tail = a1? no: chat[anchor-1]=assistant → start=1
    // → tail = [assistant a1? wait chat = all 4 msgs (no system)]
    // anchor=2 (tool), chat[1]=assistant → tail_start=1 → tail from idx1.
    assert_eq!(arr.len(), 1 + 3);
    assert_eq!(arr[1]["content"], "a1");
}
