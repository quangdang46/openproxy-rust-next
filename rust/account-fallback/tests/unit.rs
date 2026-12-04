//! Typed unit tests for the real `account-fallback` API.

use account_fallback_rs::*;
use serde_json::{Value, json};

const NOW: f64 = 1_700_000_000_000.0; // 2023-11-14T22:13:20.000Z

#[test]
fn quota_cooldown_curve() {
    assert_eq!(quota_cooldown(0.0), 2_000.0);
    assert_eq!(quota_cooldown(1.0), 2_000.0);
    assert_eq!(quota_cooldown(2.0), 4_000.0);
    assert_eq!(quota_cooldown(3.0), 8_000.0);
    assert_eq!(quota_cooldown(42.0), 300_000.0); // capped
    assert_eq!(quota_cooldown(-1.0), 2_000.0);
    assert!(quota_cooldown(f64::NAN).is_nan()); // NaN propagates
}

#[test]
fn fallback_decision_rules() {
    // Text rule, non-backoff.
    let d = check_fallback_error(500.0, "Error: no credentials configured", 0.0, None);
    assert!(d.should_fallback);
    assert_eq!(d.cooldown_ms, 120_000.0);
    assert_eq!(d.model_scoped, Some(false));

    // Backoff text rule → exponential newBackoffLevel.
    let d = check_fallback_error(500.0, "rate limit exceeded", 0.0, None);
    assert!(d.should_fallback);
    assert_eq!(d.new_backoff_level, Some(1.0));
    assert_eq!(d.cooldown_ms, 2_000.0);

    // Provider-gated rule only fires for that provider.
    let d = check_fallback_error(500.0, "request illegal", 0.0, Some("codebuddy-intl"));
    assert_eq!(d.new_backoff_level, Some(1.0));
    let d = check_fallback_error(500.0, "request illegal", 0.0, Some("other"));
    assert_eq!(d.cooldown_ms, 30_000.0); // falls through to transient

    // Status rules.
    let d = check_fallback_error(401.0, "", 0.0, None);
    assert_eq!(d.cooldown_ms, 120_000.0);
    assert_eq!(d.model_scoped, None);
    let d = check_fallback_error(429.0, "", 2.0, None);
    assert_eq!(d.new_backoff_level, Some(3.0));
    assert_eq!(d.cooldown_ms, 8_000.0);

    // Request-scoped 4xx.
    let d = check_fallback_error(400.0, "bad request", 0.0, None);
    assert!(!d.should_fallback);
    assert_eq!(d.request_scoped, Some(true));
    // 401/402/403/429 are excluded from request-scoped.
    let d = check_fallback_error(403.0, "forbidden", 0.0, None);
    assert!(d.should_fallback);

    // Default transient.
    let d = check_fallback_error(500.0, "boom", 0.0, None);
    assert_eq!(d.cooldown_ms, 30_000.0);

    // to_value sparse shape.
    let v = check_fallback_error(400.0, "x", 0.0, None).to_value();
    assert_eq!(
        v,
        json!({"shouldFallback": false, "cooldownMs": 0, "requestScoped": true})
    );
}

#[test]
fn timestamps() {
    assert!(!is_account_unavailable(None, NOW));
    assert!(is_account_unavailable(
        Some(&Timestamp::Iso("2023-11-15T00:00:00.000Z".into())),
        NOW
    ));
    assert!(!is_account_unavailable(
        Some(&Timestamp::Iso("2023-11-14T00:00:00.000Z".into())),
        NOW
    ));
    assert!(!is_account_unavailable(
        Some(&Timestamp::EpochMs(NOW - 1.0)),
        NOW
    ));
    // Invalid date → NaN → never greater.
    assert!(!is_account_unavailable(
        Some(&Timestamp::Iso("not a date".into())),
        NOW
    ));

    assert_eq!(
        get_unavailable_until(30_000.0, NOW).unwrap(),
        "2023-11-14T22:13:50.000Z"
    );
    assert!(get_unavailable_until(f64::NAN, NOW).is_err());

    assert_eq!(format_retry_after(None, NOW), "");
    assert_eq!(
        format_retry_after(Some(&Timestamp::Iso("2023-11-14T22:13:50.000Z".into())), NOW),
        "reset after 30s"
    );
    assert_eq!(
        format_retry_after(Some(&Timestamp::Iso("2023-11-14T20:13:20.000Z".into())), NOW),
        "reset after 0s"
    );
    // h/m/s composition.
    assert_eq!(
        format_retry_after(Some(&Timestamp::Iso("2023-11-15T01:18:20.000Z".into())), NOW),
        "reset after 3h 5m"
    );
}

#[test]
fn model_lock_key_and_active() {
    assert_eq!(model_lock_key(None), MODEL_LOCK_ALL);
    assert_eq!(model_lock_key(Some("")), MODEL_LOCK_ALL);
    assert_eq!(model_lock_key(Some("gpt-4")), "modelLock_gpt-4");

    let conn = json!({"modelLock_gpt-4": "2023-11-15T00:00:00.000Z"});
    assert!(is_model_lock_active(&conn, Some("gpt-4"), NOW).unwrap());
    assert!(!is_model_lock_active(&conn, Some("other"), NOW).unwrap());
    // Fallback to account-level lock.
    let conn = json!({"modelLock___all": "2023-11-15T00:00:00.000Z"});
    assert!(is_model_lock_active(&conn, Some("gpt-4"), NOW).unwrap());
    // Expired.
    let conn = json!({"modelLock_gpt-4": "2023-11-14T00:00:00.000Z"});
    assert!(!is_model_lock_active(&conn, Some("gpt-4"), NOW).unwrap());
    // null connection → TypeError message.
    assert_eq!(
        is_model_lock_active(&Value::Null, Some("x"), NOW).unwrap_err(),
        "Cannot read properties of null (reading 'modelLock_x')"
    );
}

#[test]
fn model_lock_updates() {
    assert_eq!(
        build_model_lock_update(Some("m"), 60_000.0, NOW).unwrap(),
        ("modelLock_m".to_string(), "2023-11-14T22:14:20.000Z".to_string())
    );
    assert_eq!(
        build_model_lock_update(None, 0.0, NOW).unwrap().0,
        MODEL_LOCK_ALL
    );

    let conn = json!({"modelLock_a": "x", "modelLock___all": "y", "other": 1});
    let clear = build_clear_model_locks_update(&conn).unwrap();
    assert_eq!(
        clear,
        json!({"modelLock_a": null, "modelLock___all": null})
    );
    assert!(build_clear_model_locks_update(&Value::Null).is_err());

    // Earliest active lock.
    let conn = json!({
        "modelLock_a": "2023-11-14T23:00:00.000Z",
        "modelLock_b": "2023-11-14T22:30:00.000Z",
        "modelLock_c": "2023-11-14T00:00:00.000Z" // expired
    });
    assert_eq!(
        get_earliest_model_lock_until(&conn, NOW).unwrap().as_deref(),
        Some("2023-11-14T22:30:00.000Z")
    );
}

#[test]
fn filter_and_account_state() {
    let accounts = vec![
        json!({"id": "a", "rateLimitedUntil": "2023-11-15T00:00:00.000Z"}),
        json!({"id": "b", "rateLimitedUntil": "2023-11-14T00:00:00.000Z"}),
        json!({"id": "c"}),
    ];
    let out = filter_available_accounts(&accounts, None, NOW).unwrap();
    assert_eq!(out.len(), 2);
    assert_eq!(out[0]["id"], "b");
    assert_eq!(out[1]["id"], "c");

    // Exclude by id (strict ===).
    let out = filter_available_accounts(&accounts, Some(&json!("b")), NOW).unwrap();
    assert_eq!(out.len(), 1);
    assert_eq!(out[0]["id"], "c");

    // resetAccountState.
    let acc = json!({"id": "x", "backoffLevel": 3, "rateLimitedUntil": "t"});
    let reset = reset_account_state(&acc);
    assert_eq!(reset["rateLimitedUntil"], Value::Null);
    assert_eq!(reset["backoffLevel"], json!(0));
    assert_eq!(reset["status"], "active");
    assert_eq!(reset["id"], "x"); // other fields preserved
    assert_eq!(reset_account_state(&Value::Null), Value::Null);

    // applyErrorState.
    let acc = json!({"id": "x", "backoffLevel": 0});
    let out = apply_error_state(&acc, 429.0, "rate limit", NOW).unwrap();
    assert_eq!(out["status"], "error");
    assert_eq!(out["backoffLevel"], json!(1));
    assert_eq!(out["rateLimitedUntil"], "2023-11-14T22:13:22.000Z");
    assert_eq!(out["lastError"]["status"], json!(429));
    assert_eq!(out["lastError"]["message"], "rate limit");
    assert_eq!(out["lastError"]["timestamp"], "2023-11-14T22:13:20.000Z");
}

#[test]
fn earliest_rate_limited_until() {
    let accounts = vec![
        json!({"rateLimitedUntil": "2023-11-15T00:00:00.000Z"}),
        json!({"rateLimitedUntil": "2023-11-14T23:00:00.000Z"}),
        json!({"rateLimitedUntil": "2023-11-14T00:00:00.000Z"}), // expired
        json!({}),
    ];
    assert_eq!(
        get_earliest_rate_limited_until(&accounts, NOW).unwrap().as_deref(),
        Some("2023-11-14T23:00:00.000Z")
    );
    assert_eq!(
        get_earliest_rate_limited_until(&[], NOW).unwrap(),
        None
    );
    // null element → TypeError.
    let accounts = vec![Value::Null];
    assert_eq!(
        get_earliest_rate_limited_until(&accounts, NOW).unwrap_err(),
        "Cannot read properties of null (reading 'rateLimitedUntil')"
    );
}

#[test]
fn to_number_plain_json() {
    assert_eq!(to_number(&json!(null)), 0.0);
    assert_eq!(to_number(&json!(true)), 1.0);
    assert_eq!(to_number(&json!("42")), 42.0);
    assert_eq!(to_number(&json!("0x10")), 16.0);
    assert!(to_number(&json!({})).is_nan());
    assert!(to_number(&json!("abc")).is_nan());
}
