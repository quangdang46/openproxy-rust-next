//! Typed tests; expectations pinned to JS source
//! (`open-sse/services/minimaxCodeLease.js`) and corpus rows.

use minimaxcodelease_rs::{encode_frame, is_lease_connection, resolve_lease_endpoint, FrameDecoder};
use serde_json::json;

#[test]
fn lease_connection_auth_type() {
    // JS:54 credentials?.authType === "mcode-lease"
    assert_eq!(is_lease_connection(&json!({"authType": "mcode-lease"})).unwrap(), json!(true));
    assert_eq!(is_lease_connection(&json!({})).unwrap(), json!(false));
    assert_eq!(is_lease_connection(&json!(null)).unwrap(), json!(false));
}

#[test]
fn endpoint_relative_path_errors() {
    // JS:88-90 non-absolute unix path -> AuthLeaseError message.
    let err = resolve_lease_endpoint(&json!("relative/dir"), Some(&json!("linux"))).unwrap_err();
    assert!(err.contains("absolute path"), "err={err}");
    // Non-string dataDir -> Node path type error (corpus-pinned).
    let err = resolve_lease_endpoint(&json!(true), Some(&json!([]))).unwrap_err();
    assert!(err.contains("must be of type string"), "err={err}");
}

#[test]
fn encode_frame_roundtrip_through_decoder() {
    // JS:117 encodeFrame(true) -> [0,0,0,4] + "true"; decoder push -> [true]
    let frame = encode_frame(&json!(true)).unwrap();
    assert_eq!(frame, json!({"$buffer": [0, 0, 0, 4, 116, 114, 117, 101]}));
    let mut dec = FrameDecoder::new().unwrap();
    assert_eq!(dec.push(frame).unwrap(), json!([true]));
}
