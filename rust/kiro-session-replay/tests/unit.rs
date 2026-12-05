//! Domain unit tests for `apply_kiro_session_replay` /
//! `clear_kiro_session_replay_store`.
//!
//! The session store is process-global; every test uses a unique
//! `conversationId` — but `clear_kiro_session_replay_store` wipes ALL
//! entries, so tests that call it (or depend on a stored entry surviving)
//! must hold STORE_LOCK to avoid racing each other.

use kirosessionreplay_rs::{apply_kiro_session_replay, clear_kiro_session_replay_store};
use serde_json::{Value, json};
use std::sync::Mutex;

static STORE_LOCK: Mutex<()> = Mutex::new(());

fn props(extra: Value) -> Value {
    let mut p = json!({
        "conversationId": format!("test-{}", extra["conversationId"].as_str().unwrap_or("x")),
        "modelId": "m1",
        "systemPrompt": "sys",
    });
    if let (Value::Object(pm), Value::Object(em)) = (&mut p, extra) {
        pm.extend(em);
    }
    p
}

#[test]
fn null_props_throws_destructure_error() {
    let _g = STORE_LOCK.lock().unwrap();
    let err = apply_kiro_session_replay(&Value::Null).unwrap_err();
    assert!(err.contains("Cannot destructure property 'conversationId'"), "{err}");
}

#[test]
fn non_object_props_behave_like_empty() {
    let _g = STORE_LOCK.lock().unwrap();
    for v in [json!(true), json!(5), json!("x"), json!([])] {
        let out = apply_kiro_session_replay(&v).unwrap();
        assert_eq!(out["replayed"], json!(false));
        assert_eq!(out["history"], json!([]));
    }
}

#[test]
fn first_turn_freezes_session_start_then_replays() {
    let _g = STORE_LOCK.lock().unwrap();
    clear_kiro_session_replay_store();
    let p = props(json!({
        "conversationId": "u1",
        "history": [{"userInputMessage": {"content": "hi there"}}],
        "currentMessage": {"userInputMessage": {"content": "turn2"}}
    }));
    let first = apply_kiro_session_replay(&p).unwrap();
    assert_eq!(first["replayed"], json!(false));

    let p2 = props(json!({
        "conversationId": "u1",
        "history": [{"userInputMessage": {"content": "hi there"}}],
        "currentMessage": {"userInputMessage": {"content": "turn3"}}
    }));
    let second = apply_kiro_session_replay(&p2).unwrap();
    assert_eq!(second["replayed"], json!(true));
    // the frozen session start is replayed as history head
    let hist = second["history"].as_array().unwrap();
    assert!(hist.iter().any(|h| {
        h["userInputMessage"]["content"].as_str().is_some_and(|c| c.contains("hi there"))
    }));
}

#[test]
fn changed_system_prompt_breaks_replay() {
    let _g = STORE_LOCK.lock().unwrap();
    clear_kiro_session_replay_store();
    let base = json!({
        "conversationId": "u2",
        "history": [{"userInputMessage": {"content": "q"}}],
        "currentMessage": {"userInputMessage": {"content": "a"}}
    });
    let mut p1 = props(base.clone());
    p1["systemPrompt"] = json!("sys-A");
    assert_eq!(apply_kiro_session_replay(&p1).unwrap()["replayed"], json!(false));
    let mut p2 = props(base);
    p2["systemPrompt"] = json!("sys-B");
    assert_eq!(apply_kiro_session_replay(&p2).unwrap()["replayed"], json!(false));
}

#[test]
fn non_array_history_throws_findindex_error() {
    let _g = STORE_LOCK.lock().unwrap();
    let p = props(json!({
        "conversationId": "u3",
        "history": "notarray"
    }));
    let err = apply_kiro_session_replay(&p).unwrap_err();
    assert!(err.contains("findIndex"), "{err}");
}

#[test]
fn clear_store_resets() {
    let _g = STORE_LOCK.lock().unwrap();
    clear_kiro_session_replay_store();
    let p = props(json!({
        "conversationId": "u4",
        "history": [{"userInputMessage": {"content": "x"}}]
    }));
    assert_eq!(apply_kiro_session_replay(&p).unwrap()["replayed"], json!(false));
    clear_kiro_session_replay_store();
    // after clear, same conversationId is a first turn again
    assert_eq!(apply_kiro_session_replay(&p).unwrap()["replayed"], json!(false));
}
