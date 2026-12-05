//! Typed unit tests for the Windsurf executor helpers
//! (`open-sse/executors/windsurf.js`).

use executors_windsurf::{decode_completion_chunk, grpc_web_frame, resolve_ws_model_id};
use serde_json::json;

#[test]
fn resolve_ws_model_id_echoes_unknown() {
    // Recorded: unmapped models pass through verbatim.
    assert_eq!(resolve_ws_model_id(&json!(0)).unwrap(), json!(0));
    assert_eq!(resolve_ws_model_id(&json!({})).unwrap(), json!({}));
}

#[test]
fn grpc_web_frame_layout() {
    // Recorded: grpcWebFrame(["a",1]) → [0,0,0,0,2,0,1]
    // (flag byte, BE uint32 length=2, payload ToUint8).
    let frame = grpc_web_frame(&json!(["a", 1])).unwrap();
    assert_eq!(frame, vec![0, 0, 0, 0, 2, 0, 1]);
}

#[test]
fn grpc_web_frame_empty_payload() {
    // Recorded: grpcWebFrame([]) → [0,0,0,0,0]
    assert_eq!(grpc_web_frame(&json!([])).unwrap(), vec![0, 0, 0, 0, 0]);
}

#[test]
fn grpc_web_frame_too_short_errors() {
    // Frame shorter than the 5-byte header → RangeError.
    assert!(grpc_web_frame(&json!([1])).is_err());
}

#[test]
fn decode_completion_chunk_empty_is_unknown() {
    // Recorded: decodeCompletionChunk([]) → {"kind":"unknown"}.
    assert_eq!(
        decode_completion_chunk(&json!([])).unwrap(),
        json!({"kind": "unknown"})
    );
    assert!(decode_completion_chunk(&json!(null)).is_err());
}
