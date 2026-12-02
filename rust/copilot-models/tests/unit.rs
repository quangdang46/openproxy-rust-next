//! Typed domain tests for `expand_catalog`.

use copilotmodels_rs::expand_catalog;
use serde_json::{Value, json};

fn expand(raw: Value) -> Vec<Value> {
    expand_catalog(&raw)
        .unwrap()
        .iter()
        .map(|m| m.to_value())
        .collect()
}

#[test]
fn keeps_only_chat_capable_enabled_models() {
    let raw = json!([
        {"id": "a", "capabilities": {"type": "chat"}},
        {"id": "b", "capabilities": {"type": "embedding"}},
        {"id": "c"},
        {"id": "d", "capabilities": {"type": "chat"}, "policy": {"state": "disabled"}},
        {"id": "e", "capabilities": {"type": "chat"}, "policy": {"state": "enabled"}},
        {"id": "f", "capabilities": {"type": "chat"}, "policy": null},
        {"id": "g", "capabilities": {"type": "chat"}, "policy": 0},
        {"id": "h", "capabilities": {"type": "chat"}, "policy": "yes"},
        "not-an-object",
        42,
        null,
        [1, 2],
    ]);
    let out = expand(raw);
    let ids: Vec<&str> = out.iter().map(|m| m["id"].as_str().unwrap()).collect();
    // a: no policy → kept. d: disabled → dropped. e: enabled → kept.
    // f/g: falsy policy → kept. h: truthy non-object policy → state
    // undefined ≠ "enabled" → dropped. c/b: wrong/missing type → dropped.
    assert_eq!(ids, vec!["a", "e", "f", "g"]);
}

#[test]
fn dedups_by_id_first_wins() {
    let raw = json!([
        {"id": "x", "name": "first", "capabilities": {"type": "chat"}},
        {"id": "x", "name": "second", "capabilities": {"type": "chat"}},
        {"id": "y", "capabilities": {"type": "chat"}},
    ]);
    let out = expand(raw);
    assert_eq!(out.len(), 2);
    assert_eq!(out[0]["name"], json!("first"));
    // name falls back to id.
    assert_eq!(out[1]["name"], json!("y"));
}

#[test]
fn dedup_same_value_zero_across_json_shapes() {
    let raw = json!([
        {"id": 1, "capabilities": {"type": "chat"}},
        {"id": 1.0, "capabilities": {"type": "chat"}},
        {"id": "1", "capabilities": {"type": "chat"}},
        {"id": true, "capabilities": {"type": "chat"}},
        {"id": {"a": 1}, "capabilities": {"type": "chat"}},
        {"id": {"a": 1}, "capabilities": {"type": "chat"}},
    ]);
    let out = expand(raw);
    // 1 and 1.0 are SameValueZero-equal → deduped; "1"/true distinct;
    // two structurally identical objects are distinct JS identities.
    // 6 entries − 1 numeric dup = 5.
    assert_eq!(out.len(), 5);
}

#[test]
fn falsy_ids_are_skipped() {
    let raw = json!([
        {"id": "", "capabilities": {"type": "chat"}},
        {"id": 0, "capabilities": {"type": "chat"}},
        {"id": false, "capabilities": {"type": "chat"}},
        {"id": null, "capabilities": {"type": "chat"}},
        {"capabilities": {"type": "chat"}},
        {"id": [], "capabilities": {"type": "chat"}},
    ]);
    // [] is truthy in JS — kept, name falls back to the array id.
    let out = expand(raw);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0]["id"], json!([]));
    assert_eq!(out[0]["name"], json!([]));
}

#[test]
fn name_uses_first_truthy() {
    let raw = json!([
        {"id": "a", "name": "", "capabilities": {"type": "chat"}},
        {"id": "b", "name": 0, "capabilities": {"type": "chat"}},
        {"id": "c", "name": "named", "capabilities": {"type": "chat"}},
    ]);
    let out = expand(raw);
    assert_eq!(out[0]["name"], json!("a"));
    assert_eq!(out[1]["name"], json!("b"));
    assert_eq!(out[2]["name"], json!("named"));
}

#[test]
fn string_and_non_iterable_inputs() {
    // Strings iterate code points → all non-objects → empty result.
    assert!(expand_catalog(&json!("abc")).unwrap().is_empty());
    assert!(expand_catalog(&json!("")).unwrap().is_empty());
    // null/undefined-ish/bool/number/plain object → TypeError.
    for bad in [Value::Null, json!(true), json!(0), json!({}), json!({"a": 1})] {
        let err = expand_catalog(&bad).unwrap_err();
        assert_eq!(err, "TypeError: raw is not iterable");
    }
}
