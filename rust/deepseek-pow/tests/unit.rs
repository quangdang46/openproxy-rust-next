//! Domain unit tests for the DeepSeek PoW helpers.

use deepseek_pow_rs::{find_deep_seek_pow_nonce, solve_deep_seek_pow};
use serde_json::{Value, json};

const ALGORITHM: &str = "DeepSeekHashV1";
// 64 hex chars → 32 target bytes; an all-zero target is a valid shape.
const CHALLENGE: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[test]
fn find_nonce_returns_number_or_minus_one() {
    // difficulty "x" → NaN → 0 iterations → -1
    let out = find_deep_seek_pow_nonce(&json!("p"), &json!(CHALLENGE), &json!("x")).unwrap();
    assert_eq!(out, json!(-1));
    // tiny difficulty still can't hit an all-zero 32-byte target
    let out = find_deep_seek_pow_nonce(&json!("p"), &json!(CHALLENGE), &json!(3)).unwrap();
    assert_eq!(out, json!(-1));
}

#[test]
fn find_nonce_type_errors() {
    // null challenge → TypeError reading 'slice'
    let err = find_deep_seek_pow_nonce(&json!("p"), &Value::Null, &json!(1)).unwrap_err();
    assert!(err.contains("slice"), "{err}");
    // non-string/array challenge → challenge.slice is not a function
    let err = find_deep_seek_pow_nonce(&json!("p"), &json!(5), &json!(1)).unwrap_err();
    assert!(err.contains("challenge.slice"), "{err}");
}

#[test]
fn solve_validation_order() {
    // algorithm checked first
    let err = solve_deep_seek_pow(
        &json!("nope"), &json!(CHALLENGE), &json!("s"), &json!(1), &json!(0),
    )
    .unwrap_err();
    assert!(err.starts_with("Unsupported DeepSeek PoW algorithm:"), "{err}");
    // then challenge shape
    let err = solve_deep_seek_pow(
        &json!(ALGORITHM), &json!("zz"), &json!("s"), &json!(1), &json!(0),
    )
    .unwrap_err();
    assert!(err.contains("64-character"), "{err}");
    // then salt
    let err = solve_deep_seek_pow(
        &json!(ALGORITHM), &json!(CHALLENGE), &json!(""), &json!(1), &json!(0),
    )
    .unwrap_err();
    assert!(err.contains("salt"), "{err}");
    // then difficulty
    let err = solve_deep_seek_pow(
        &json!(ALGORITHM), &json!(CHALLENGE), &json!("s"), &json!(0), &json!(0),
    )
    .unwrap_err();
    assert!(err.contains("difficulty"), "{err}");
    // then expiry
    let err = solve_deep_seek_pow(
        &json!(ALGORITHM), &json!(CHALLENGE), &json!("s"), &json!(1), &json!(-1),
    )
    .unwrap_err();
    assert!(err.contains("expiry"), "{err}");
}

#[test]
fn solve_valid_args_runs_pow() {
    // all-zero target: nonce search runs `difficulty` iterations then -1.
    let out = solve_deep_seek_pow(
        &json!(ALGORITHM),
        &json!(CHALLENGE),
        &json!("salt"),
        &json!(2),
        &json!(1700000000),
    )
    .unwrap();
    assert_eq!(out, json!(-1));
}
