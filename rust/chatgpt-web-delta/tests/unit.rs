//! Typed unit tests for the `delta_encoding: v1` codec — domain semantics
//! the 12-case recorded corpus under-covers (it is almost entirely
//! non-string TypeError recordings).

use chatgptwebdelta_rs::{parse_chatgpt_web_encoded_item, ChatGptWebDeltaDecoder};
use serde_json::{json, Value};

fn sse(event: &str, data: &str) -> String {
    format!("event: {event}\ndata: {data}\n\n")
}

fn delta(payload: &str) -> String {
    sse("delta", payload)
}

fn begin_stream() -> String {
    sse("delta_encoding", "\"v1\"")
}

fn decoder() -> ChatGptWebDeltaDecoder {
    ChatGptWebDeltaDecoder::new()
}

#[test]
fn parse_empty_and_comments() {
    assert_eq!(parse_chatgpt_web_encoded_item(""), vec![]);
    // Comment lines and non-data/event fields are ignored; no dispatch
    // without data.
    assert_eq!(
        parse_chatgpt_web_encoded_item(": keepalive\nfoo: bar\n\n"),
        vec![]
    );
}

#[test]
fn parse_done_and_json() {
    let events = parse_chatgpt_web_encoded_item("data: {\"a\":1}\n\ndata: [DONE]\n\n");
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].event, "message");
    assert_eq!(events[0].data, "{\"a\":1}");
    assert_eq!(events[0].json, Some(json!({"a": 1})));
    assert!(!events[0].done);
    assert!(events[1].done);
    assert_eq!(events[1].json, None);
}

#[test]
fn parse_multiline_data_and_crlf() {
    // \r\n normalized; multiple data: lines join with \n.
    let input = "event: delta\r\ndata: {\"p\":\r\ndata: \"/x\"}\r\n\r\n";
    let events = parse_chatgpt_web_encoded_item(input);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event, "delta");
    assert_eq!(events[0].data, "{\"p\":\n\"/x\"}");
    assert_eq!(events[0].json, Some(json!({"p": "/x"})));
}

#[test]
fn parse_bad_json_yields_none() {
    let events = parse_chatgpt_web_encoded_item("data: {not json}\n\n");
    assert_eq!(events[0].json, None);
    assert!(!events[0].done);
}

#[test]
fn decoder_lifecycle_add_replace_append() {
    let mut d = decoder();
    assert_eq!(d.snapshot(), Value::Null);

    d.ingest(&begin_stream()).unwrap();
    // add at root path "/"
    d.ingest(&delta("{\"p\":\"\",\"o\":\"add\",\"v\":{\"a\":1}}")).unwrap();
    assert_eq!(d.snapshot(), json!({"a": 1}));

    // replace at /a (a is a number → replace still works).
    let r = d.ingest(&delta("{\"p\":\"/a\",\"o\":\"replace\",\"v\":\"hi\"}"));
    assert!(r.is_ok());
    assert_eq!(d.snapshot(), json!({"a": "hi"}));

    // append onto the existing string concatenates (p inherited = /a).
    d.ingest(&delta("{\"o\":\"append\",\"v\":\"!\"}")).unwrap();
    assert_eq!(d.snapshot(), json!({"a": "hi!"}));
}

#[test]
fn decoder_inherits_path_and_operation() {
    let mut d2 = decoder();
    d2.ingest(&begin_stream()).unwrap();
    d2.ingest(&delta("{\"p\":\"\",\"o\":\"add\",\"v\":{\"x\":[\"a\"]}}")).unwrap();
    d2.ingest(&delta("{\"p\":\"/x/0\",\"o\":\"append\",\"v\":\"b\"}")).unwrap();
    assert_eq!(d2.snapshot(), json!({"x": ["ab"]}));
    // Inheritance: omit p and o entirely → reuses /x/0 + append.
    d2.ingest(&delta("{\"v\":\"c\"}")).unwrap();
    assert_eq!(d2.snapshot(), json!({"x": ["abc"]}));
}

#[test]
fn decoder_array_indices() {
    let mut d = decoder();
    d.ingest(&begin_stream()).unwrap();
    d.ingest(&delta("{\"p\":\"\",\"o\":\"add\",\"v\":[1,2]}"))
        .unwrap();
    // "-" appends at end for add.
    d.ingest(&delta("{\"p\":\"/-\",\"o\":\"add\",\"v\":3}")).unwrap();
    assert_eq!(d.snapshot(), json!([1, 2, 3]));
    // replace index 1.
    d.ingest(&delta("{\"p\":\"/1\",\"o\":\"replace\",\"v\":9}")).unwrap();
    assert_eq!(d.snapshot(), json!([1, 9, 3]));
    // out-of-bounds replace errors.
    assert!(d.ingest(&delta("{\"p\":\"/9\",\"o\":\"replace\",\"v\":0}")).is_err());
}

#[test]
fn decoder_patch_root() {
    let mut d = decoder();
    d.ingest(&begin_stream()).unwrap();
    d.ingest(&delta("{\"p\":\"\",\"o\":\"add\",\"v\":{\"a\":{\"b\":1}}}"))
        .unwrap();
    // Root patch: array of {p,o,v} entries.
    d.ingest(&delta(
        "{\"p\":\"\",\"o\":\"patch\",\"v\":[{\"p\":\"/a/b\",\"o\":\"replace\",\"v\":2},{\"p\":\"/c\",\"o\":\"add\",\"v\":true}]}",
    ))
    .unwrap();
    assert_eq!(d.snapshot(), json!({"a": {"b": 2}, "c": true}));
}

#[test]
fn decoder_rejects_unsafe_keys() {
    let mut d = decoder();
    d.ingest(&begin_stream()).unwrap();
    let err = d
        .ingest(&delta("{\"p\":\"\",\"o\":\"add\",\"v\":{\"__proto__\":{\"x\":1}}}"))
        .unwrap_err();
    assert!(err.contains("Unsafe object key"), "{err}");
    // Pointer segment rejection too.
    let err2 = d
        .ingest(&delta("{\"p\":\"/__proto__/x\",\"o\":\"add\",\"v\":1}"))
        .unwrap_err();
    assert!(err2.contains("Unsafe JSON Pointer"), "{err2}");
}

#[test]
fn decoder_error_preserves_partial_mutation() {
    let mut d = decoder();
    d.ingest(&begin_stream()).unwrap();
    d.ingest(&delta("{\"p\":\"\",\"o\":\"add\",\"v\":{\"a\":1}}")).unwrap();
    // Second delta in a later chunk errors; first mutation persists.
    assert!(d.ingest(&delta("{\"p\":\"/missing\",\"o\":\"replace\",\"v\":2}")).is_err());
    assert_eq!(d.snapshot(), json!({"a": 1}));
}

#[test]
fn decoder_unsupported_encoding_and_reset() {
    let mut d = decoder();
    // delta_encoding with json !== "v1" → error.
    let err = d.ingest(&sse("delta_encoding", "\"v2\"")).unwrap_err();
    assert!(err.contains("Unsupported ChatGPT Web delta encoding"), "{err}");
    // v1 resets document/lastPath/lastOperation/streamDone.
    d.ingest(&begin_stream()).unwrap();
    d.ingest(&delta("{\"p\":\"\",\"o\":\"add\",\"v\":{\"a\":1}}")).unwrap();
    d.ingest(&begin_stream()).unwrap();
    assert_eq!(d.snapshot(), Value::Null);
}

#[test]
fn decoder_missing_v_stores_undefined_marker() {
    let mut d = decoder();
    d.ingest(&begin_stream()).unwrap();
    d.ingest(&delta("{\"p\":\"\",\"o\":\"add\",\"v\":{\"b\":0}}")).unwrap();
    // No "v" member → JS undefined is stored in the document.
    d.ingest(&delta("{\"p\":\"/a\",\"o\":\"add\"}")).unwrap();
    assert_eq!(d.snapshot(), json!({"b": 0, "a": {"$undefined": true}}));
}

#[test]
fn decoder_done_flag() {
    let mut d = decoder();
    let mut input = begin_stream();
    input.push_str("data: [DONE]\n\n");
    let out = d.ingest(&input).unwrap();
    assert!(out.done);
    assert!(out.events.iter().any(|e| e.done));
}

#[test]
fn parse_event_name_default_and_custom() {
    let events = parse_chatgpt_web_encoded_item("data: 1\n\nevent:\ndata: 2\n\n");
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].event, "message");
    // `event:` with empty value resets to "message".
    assert_eq!(events[1].event, "message");
    let events = parse_chatgpt_web_encoded_item("event: foo\ndata: 1\n\n");
    assert_eq!(events[0].event, "foo");
}
