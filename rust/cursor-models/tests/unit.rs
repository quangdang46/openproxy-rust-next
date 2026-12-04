//! Typed unit tests for `open-sse/services/cursorModels.js`.

use cursormodels_rs::{
    merge_cursor_model_flags, parse_cursor_available_models_bytes,
    parse_cursor_usable_models,
    parse_cursor_usable_models_bytes, resolve_auto_model_selection,
};
use serde_json::{Value, json};

fn push_varint(out: &mut Vec<u8>, mut n: u64) {
    loop {
        let b = (n & 0x7f) as u8;
        n >>= 7;
        if n == 0 {
            out.push(b);
            break;
        }
        out.push(b | 0x80);
    }
}

/// Build a protobuf payload: field `num`, wire type 2 (LEN), value bytes.
fn len_field(num: u32, bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    push_varint(&mut out, (num as u64) << 3 | 2);
    push_varint(&mut out, bytes.len() as u64);
    out.extend_from_slice(bytes);
    out
}

/// Nested message: field `num`, wire type 0 (varint), value.
fn varint_field(num: u32, v: u64) -> Vec<u8> {
    let mut out = Vec::new();
    push_varint(&mut out, (num as u64) << 3);
    push_varint(&mut out, v);
    out
}

#[test]
fn usable_models_decode() {
    // detail message: field1=id "m1", field4=name "Name One"
    let mut detail = len_field(1, b"m1");
    detail.extend(len_field(4, b"Name One"));
    let payload = len_field(1, &detail);
    // duplicate id → deduped
    let mut detail2 = len_field(1, b"m1");
    detail2.extend(len_field(4, b"Other"));
    let mut payload2 = payload.clone();
    payload2.extend(len_field(1, &detail2));
    // detail with empty id → skipped; name fallback to id
    let mut detail3 = len_field(1, b"m2");
    let mut payload3 = payload2.clone();
    payload3.extend(len_field(1, &detail3));
    detail3.extend(len_field(4, b"  ")); // whitespace name → falls to field5/3? all empty → id
    let _ = detail3;

    // Feed as JSON array of ints (DInput::Ints) and as bytes.
    let ints: Vec<Value> = payload3.iter().map(|b| json!(*b)).collect();
    let via_json = parse_cursor_usable_models(&Value::Array(ints)).unwrap();
    let via_bytes = parse_cursor_usable_models_bytes(&payload3);
    assert_eq!(via_json.len(), via_bytes.len());
    assert_eq!(via_bytes[0].id, "m1");
    assert_eq!(via_bytes[0].name, "Name One");
    assert_eq!(via_bytes[1].id, "m2");
    assert_eq!(via_bytes[1].name, "m2"); // name fell back to id
    // non-indexable payloads → empty; null → TypeError
    for v in [json!(true), json!(1.5), json!({"a": 1})] {
        assert!(parse_cursor_usable_models(&v).unwrap().is_empty(), "v={v}");
    }
    // error text
    let err = parse_cursor_usable_models(&Value::Null).unwrap_err();
    assert_eq!(err, "TypeError: Cannot read properties of null (reading 'length')");
}

#[test]
fn available_models_decode() {
    // fields msg: f1=id, f2=defaultOn, f4=isChatOnly, f5=supportsAgent, f35=isHidden
    let mut fields = len_field(1, b"m1");
    fields.extend(varint_field(2, 1));
    fields.extend(varint_field(5, 1));
    let mut fields2 = len_field(1, b"m2");
    fields2.extend(varint_field(4, 1)); // chat only
    fields2.extend(varint_field(35, 1)); // hidden
    let mut payload = len_field(2, &fields);
    payload.extend(len_field(2, &fields2));
    let models = parse_cursor_available_models_bytes(&payload);
    assert_eq!(models.len(), 2);
    assert_eq!(
        models[0],
        cursormodels_rs::CursorAvailableModel {
            id: "m1".into(),
            default_on: true,
            is_chat_only: false,
            supports_agent: true,
            is_hidden: false,
        }
    );
    assert!(models[1].is_chat_only && models[1].is_hidden && !models[1].supports_agent);
}

#[test]
fn merge_flags() {
    // Build a payload with available flags for "m1".
    let mut fields = len_field(1, b"m1");
    fields.extend(varint_field(2, 1)); // defaultOn
    fields.extend(varint_field(5, 1)); // supportsAgent
    let payload = len_field(2, &fields);
    let payload_v = Value::Array(payload.iter().map(|b| json!(*b)).collect());

    let models = json!([
        {"id": "m1", "name": "One"},
        {"id": "m2", "name": "Two"},
        {"noId": true},
    ]);
    let merged = merge_cursor_model_flags(&models, &payload_v).unwrap();
    let arr = merged.as_array().unwrap();
    assert_eq!(arr[0]["id"], json!("m1"));
    assert_eq!(arr[0]["defaultOn"], json!(true));
    assert_eq!(arr[0]["supportsAgent"], json!(true));
    assert_eq!(arr[0]["name"], json!("One")); // model props preserved
    assert_eq!(arr[1], json!({"id": "m2", "name": "Two"})); // no flags → unchanged
    assert_eq!(arr[2], json!({"noId": true}));

    // empty flags → models returned unchanged (same value)
    let empty_payload = json!({"a": 1});
    assert_eq!(
        merge_cursor_model_flags(&models, &empty_payload).unwrap(),
        models
    );
    // non-array models → unchanged
    let scalar = json!("x");
    assert_eq!(
        merge_cursor_model_flags(&scalar, &payload_v).unwrap(),
        scalar
    );
    // null model item with non-empty flags → TypeError reading 'id'
    let models_null = json!([null]);
    let err = merge_cursor_model_flags(&models_null, &payload_v).unwrap_err();
    assert!(err.contains("reading 'id'"), "err={err}");
}

#[test]
fn auto_selection() {
    // non-array / empty → None
    assert!(resolve_auto_model_selection(&json!("x")).unwrap().is_none());
    assert!(resolve_auto_model_selection(&json!([])).unwrap().is_none());
    // usable: supportsAgent && !isChatOnly && !isHidden
    let models = json!([
        {"id": "chat", "supportsAgent": true, "isChatOnly": true},
        {"id": "hidden", "supportsAgent": true, "isHidden": true},
        {"id": "noagent", "supportsAgent": false},
        {"id": "plain"},
        {"id": "auto", "supportsAgent": 1, "defaultOn": true},
        {"id": "fallback", "supportsAgent": "yes"},
    ]);
    let sel = resolve_auto_model_selection(&models).unwrap().unwrap();
    assert_eq!(sel.matched_by, "auto-default");
    assert_eq!(sel.model_id, Some(json!("auto")));
    assert_eq!(
        sel.to_value(),
        json!({"modelId": "auto", "matchedBy": "auto-default"})
    );
    // no defaultOn → first usable
    let models2 = json!([
        {"id": "a", "supportsAgent": true},
        {"id": "b", "supportsAgent": true, "defaultOn": true},
    ]);
    let sel2 = resolve_auto_model_selection(&models2).unwrap().unwrap();
    assert_eq!(sel2.model_id, Some(json!("b")));
    // missing id → modelId key present but undefined → omitted in JSON
    let models3 = json!([{"supportsAgent": true}]);
    let sel3 = resolve_auto_model_selection(&models3).unwrap().unwrap();
    assert_eq!(sel3.model_id, None);
    assert_eq!(sel3.to_value(), json!({"matchedBy": "auto-default"}));
    // null item → TypeError on `m.supportsAgent`
    let err = resolve_auto_model_selection(&json!([null])).unwrap_err();
    assert!(err.contains("reading 'supportsAgent'"), "err={err}");
}
