//! Domain unit tests for the session-identity API.
//!
//! The session stores are process-global; tests use unique keys and/or
//! `clear_session_store` (tests run in parallel — clear is only used
//! where no other test's keys can collide, via unique id prefixes).

use sessionmanager_rs::{
    clear_session_store, derive_session_id, generate_binary_style_id, resolve_continuation_id,
    resolve_session_id, resolve_session_identity, to_numeric_session_id,
};
use serde_json::{Value, json};
use std::sync::Mutex;

// The session stores are process-global and `clear_session_store` wipes
// ALL of them — serialize every test that touches the stores.
static STORE_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn derive_session_id_stable_per_connection() {
    let _g = STORE_LOCK.lock().unwrap();
    let a = derive_session_id("conn-A").unwrap();
    let b = derive_session_id("conn-A").unwrap();
    assert_eq!(a, b, "same connectionId → same stored id");
    let c = derive_session_id("conn-B").unwrap();
    assert_ne!(a, c);
    assert!(a.contains('-'), "uuid shape: {a}");
}

#[test]
fn derive_session_id_empty_is_generated() {
    let _g = STORE_LOCK.lock().unwrap();
    let a = derive_session_id("").unwrap();
    let b = derive_session_id("").unwrap();
    // falsy connectionId → fresh binary-style id each call
    assert_ne!(a, b);
    assert!(a.contains('-'));
}

#[test]
fn generate_binary_style_id_shape() {
    let _g = STORE_LOCK.lock().unwrap();
    let id = generate_binary_style_id().unwrap();
    // uuid + decimal timestamp suffix
    assert!(id.len() > 36);
    assert!(id[..36].contains('-'));
    assert!(id[36..].chars().all(|c| c.is_ascii_digit()));
}

#[test]
fn resolve_session_identity_prefers_client_header() {
    let _g = STORE_LOCK.lock().unwrap();
    let props = json!({
        "headers": {"x-session-id": "client-sess"},
        "connectionId": "conn-X"
    });
    let out = resolve_session_identity(&props).unwrap();
    assert_eq!(out["sessionId"], json!("client-sess"));
    assert_eq!(out["ephemeral"], json!(false));
}

#[test]
fn resolve_session_identity_workspace_fallback() {
    let _g = STORE_LOCK.lock().unwrap();
    let props = json!({"workspaceId": "ws-123"});
    let out = resolve_session_identity(&props).unwrap();
    assert_eq!(out["sessionId"], json!("ws-123"));
    assert_eq!(out["ephemeral"], json!(false));
}

#[test]
fn resolve_session_identity_kiro_scope_is_ephemeral() {
    let _g = STORE_LOCK.lock().unwrap();
    let props = json!({"scope": "kiro"});
    let out = resolve_session_identity(&props).unwrap();
    assert_eq!(out["ephemeral"], json!(true));
    assert!(out["sessionId"].as_str().unwrap().contains('-'));
}

#[test]
fn resolve_session_id_returns_only_id() {
    let _g = STORE_LOCK.lock().unwrap();
    let props = json!({"workspaceId": "ws-only-id"});
    let out = resolve_session_id(&props).unwrap();
    assert_eq!(out, json!("ws-only-id"));
}

#[test]
fn resolve_session_id_null_arg_throws() {
    let _g = STORE_LOCK.lock().unwrap();
    let err = resolve_session_id(&Value::Null).unwrap_err();
    assert!(err.contains("destructure"), "{err}");
}

#[test]
fn continuation_id_stable_and_ephemeral() {
    let _g = STORE_LOCK.lock().unwrap();
    let props = json!({"sessionId": "s1", "connectionId": "c1"});
    let a = resolve_continuation_id(&props).unwrap();
    let b = resolve_continuation_id(&props).unwrap();
    assert_eq!(a, b, "same key → same continuation id");

    let eph = json!({"sessionId": "s1", "ephemeral": true});
    let e1 = resolve_continuation_id(&eph).unwrap();
    let e2 = resolve_continuation_id(&eph).unwrap();
    assert_ne!(e1, e2, "ephemeral → fresh uuid each call");
}

#[test]
fn to_numeric_session_id_rules() {
    let _g = STORE_LOCK.lock().unwrap();
    // integer-like passes through
    assert_eq!(to_numeric_session_id(&json!("-12345")).unwrap(), json!("-12345"));
    assert_eq!(to_numeric_session_id(&json!("42")).unwrap(), json!("42"));
    // non-integer → -<u64>
    let out = to_numeric_session_id(&json!("abc-session")).unwrap();
    let s = out.as_str().unwrap();
    assert!(s.starts_with('-') && s[1..].chars().all(|c| c.is_ascii_digit()));
    // non-string/oversized → null
    assert_eq!(to_numeric_session_id(&json!(null)).unwrap(), Value::Null);
    assert_eq!(
        to_numeric_session_id(&json!("x".repeat(300))).unwrap(),
        Value::Null
    );
}

#[test]
fn clear_store_resets_derived_ids() {
    let _g = STORE_LOCK.lock().unwrap();
    // parallel-safe: uses a unique connection id
    let key = "clear-test-conn";
    let before = derive_session_id(key).unwrap();
    clear_session_store();
    let after = derive_session_id(key).unwrap();
    assert_ne!(before, after, "cleared store → new id");
}
