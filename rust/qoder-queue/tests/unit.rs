//! Typed unit tests for `open-sse/shared/qoder/queue.js` sync exports.

use qoder_queue_rs::{
    QoderQueueInfo, QoderQueueStatus, compute_qoder_queue_delay_ms,
    is_qoder_queued_body, parse_qoder_queue_info, parse_qoder_queue_status,
};
use serde_json::{Value, json};

#[test]
fn queue_info_positive_isQueued() {
    let input = json!({
        "code": " 10605 ",
        "isQueued": true,
        "modelKey": " qwen-max ",
        "queueCount": "3",
        "retryAfterSeconds": 45,
        "waitTime": "12.5",
        "serviceAvailable": "false",
        "queueType": "paid",
        "subCode": "RESOURCE_LIMIT"
    });
    let info = parse_qoder_queue_info(&input).expect("queued");
    assert_eq!(info.code.as_deref(), Some("10605")); // trimmed
    assert_eq!(info.is_queued, Some(true));
    assert_eq!(info.model_key.as_deref(), Some("qwen-max"));
    assert_eq!(info.queue_count, Some(3.0));
    assert_eq!(info.retry_after_seconds, Some(45.0));
    assert_eq!(info.wait_time, Some(12.5));
    assert_eq!(info.service_available, Some(false));
    assert_eq!(info.queue_type.as_deref(), Some("paid"));
    assert_eq!(info.sub_code.as_deref(), Some("RESOURCE_LIMIT"));
    assert!(is_qoder_queued_body(&input));
}

#[test]
fn queue_info_predicate_variants() {
    // serviceAvailable === false alone triggers.
    assert!(parse_qoder_queue_info(&json!({"serviceAvailable": false})).is_some());
    // subCode RESOURCE_LIMIT alone triggers.
    assert!(parse_qoder_queue_info(&json!({"subCode": "RESOURCE_LIMIT"})).is_some());
    // code "10605" alone triggers.
    assert!(parse_qoder_queue_info(&json!({"code": "10605"})).is_some());
    // isQueued "true" string does NOT trigger (strict bool required for
    // the predicate? — predicate is `=== true`, and to_bool accepts
    // "true" → is_queued Some(true) → triggers).
    assert!(parse_qoder_queue_info(&json!({"isQueued": "true"})).is_some());
    // Non-queued shapes → None.
    for v in [
        json!(null),
        json!(0),
        json!(""),
        json!("not json"),
        json!({"code": "99999"}),
        json!({"isQueued": false}),
        json!({"serviceAvailable": true}),
        json!({"subCode": "OTHER"}),
        json!([]),
    ] {
        assert!(parse_qoder_queue_info(&v).is_none(), "v={v}");
        assert!(!is_qoder_queued_body(&v), "v={v}");
    }
}

#[test]
fn queue_info_bfs_nested_and_json_strings() {
    // Queue fields nested under `error.data` (objects and JSON strings).
    let inner = json!({"isQueued": true, "queueCount": 7});
    let input = json!({
        "error": {"data": inner},
        "body": "{\"message\": {\"code\": \"10605\", \"waitTime\": 9}}"
    });
    let info = parse_qoder_queue_info(&input).expect("queued");
    assert_eq!(info.is_queued, Some(true));
    assert_eq!(info.queue_count, Some(7.0));
    assert_eq!(info.code.as_deref(), Some("10605")); // BFS order: error.data first
    assert_eq!(info.wait_time, Some(9.0));

    // Root JSON string input is parsed first.
    let s = json!("{\"isQueued\": true, \"modelKey\": \"m\"}");
    let info = parse_qoder_queue_info(&s).expect("queued");
    assert_eq!(info.model_key.as_deref(), Some("m"));

    // String that doesn't parse → None.
    assert!(parse_qoder_queue_info(&json!("{bad json")).is_none());
    assert!(parse_qoder_queue_info(&json!("[1,2]")).is_none()); // array root: no fields → not queued
}

#[test]
fn queue_info_field_coercion_edges() {
    let input = json!({
        "isQueued": true,
        "code": 10605,          // number → to_js_string? No: to_js_string only accepts strings → None
        "queueCount": "abc",    // non-numeric → None
        "waitTime": "1e3",      // regex rejects exponent → None
        "retryAfterSeconds": "  42  ", // trimmed numeric → Some(42)
        "modelKey": "   ",      // blank → None
        "serviceAvailable": "yes", // not true/false → None
    });
    let info = parse_qoder_queue_info(&input).expect("queued via isQueued");
    assert_eq!(info.code, None);
    assert_eq!(info.queue_count, None);
    assert_eq!(info.wait_time, None);
    assert_eq!(info.retry_after_seconds, Some(42.0));
    assert_eq!(info.model_key, None);
    assert_eq!(info.service_available, None);
}

#[test]
fn queue_status_root_only() {
    // Nested queue fields are NOT seen (no BFS).
    let nested = json!({"wrapper": {"isQueued": true}});
    assert!(parse_qoder_queue_status(&nested).is_none());

    let ok = json!({
        "isQueued": true,
        "serviceAvailable": "false",
        "modelKey": " k ",
        "queueCount": "2",
        "retryAfterSeconds": 30,
        "waitTime": 5,
        "queueType": "free"
    });
    let st = parse_qoder_queue_status(&ok).expect("status");
    assert!(st.is_queued);
    assert_eq!(st.service_available, Some(false));
    assert_eq!(st.model_key.as_deref(), Some("k"));
    assert_eq!(st.queue_count, Some(2.0));
    assert_eq!(st.retry_after_seconds, Some(30.0));
    assert_eq!(st.wait_time, Some(5.0));
    assert_eq!(st.queue_type.as_deref(), Some("free"));

    // isQueued must be a strict bool or "true"/"false" string.
    assert!(parse_qoder_queue_status(&json!({"isQueued": "yes"})).is_none());
    assert!(parse_qoder_queue_status(&json!({"isQueued": 1})).is_none());
    assert!(parse_qoder_queue_status(&json!("{\"isQueued\": false}")).is_some());
    assert!(parse_qoder_queue_status(&json!(null)).is_none());
    assert!(parse_qoder_queue_status(&json!(5)).is_none());
}

#[test]
fn delay_ms_clamps() {
    // No hint → 30_000 default.
    assert_eq!(compute_qoder_queue_delay_ms(None, None, false), 30_000.0);
    // hint seconds → ms (10s → 10_000 → clamped up to the 15_000 floor).
    assert_eq!(compute_qoder_queue_delay_ms(Some(45.0), None, false), 45_000.0);
    assert_eq!(compute_qoder_queue_delay_ms(Some(10.0), None, false), 15_000.0);
    // retryAfterSeconds wins over waitTime.
    assert_eq!(compute_qoder_queue_delay_ms(Some(20.0), Some(50.0), false), 20_000.0);
    // waitTime fallback.
    assert_eq!(compute_qoder_queue_delay_ms(None, Some(50.0), false), 50_000.0);
    // clamp low/high.
    assert_eq!(compute_qoder_queue_delay_ms(Some(1.0), None, false), 15_000.0);
    assert_eq!(compute_qoder_queue_delay_ms(Some(120.0), None, false), 60_000.0);
    // from_status floor.
    assert_eq!(compute_qoder_queue_delay_ms(Some(10.0), None, true), 30_000.0);
    assert_eq!(compute_qoder_queue_delay_ms(None, None, true), 30_000.0);
    assert_eq!(compute_qoder_queue_delay_ms(Some(45.0), None, true), 45_000.0);
}

#[test]
fn to_value_shapes() {
    let info = QoderQueueInfo {
        code: Some("10605".into()),
        is_queued: Some(true),
        ..Default::default()
    };
    let v = info.to_value();
    assert_eq!(v["code"], json!("10605"));
    assert_eq!(v["isQueued"], json!(true));
    assert_eq!(v["waitTime"], Value::Null); // None → null
    assert!(v.get("subCode").is_some()); // all keys present

    let st = QoderQueueStatus {
        is_queued: false,
        service_available: None,
        model_key: None,
        queue_type: None,
        queue_count: None,
        retry_after_seconds: None,
        wait_time: None,
    };
    let v = st.to_value();
    assert_eq!(v["isQueued"], json!(false));
    assert_eq!(v["modelKey"], Value::Null);
}
