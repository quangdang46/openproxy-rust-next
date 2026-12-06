use serde_json::json;
use stream::{sse_headers, sse_headers_cors, sse_headers_no_buffer, PENDING_COMPLETION_FLUSH_MS, SSE_DONE, STREAM_FIRST_CHUNK_TIMEOUT_MS, STREAM_MODE_PASSTHROUGH, STREAM_MODE_TRANSLATE, STREAM_STALL_TIMEOUT_MS};

#[test]
fn constants() {
    assert_eq!(SSE_DONE, "data: [DONE]\n\n");
    assert_eq!(PENDING_COMPLETION_FLUSH_MS, 3000);
    assert_eq!(STREAM_STALL_TIMEOUT_MS, 360_000);
    assert_eq!(STREAM_FIRST_CHUNK_TIMEOUT_MS, 200_000);
    assert_eq!((STREAM_MODE_TRANSLATE, STREAM_MODE_PASSTHROUGH), ("translate", "passthrough"));
    assert_eq!(sse_headers(), json!({"Content-Type": "text/event-stream", "Cache-Control": "no-cache", "Connection": "keep-alive"}));
    assert_eq!(sse_headers_no_buffer()["X-Accel-Buffering"], "no");
    assert_eq!(sse_headers_cors()["Access-Control-Allow-Origin"], "*");
}
