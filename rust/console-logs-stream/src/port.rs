//! Pure SSE framing ported from
//! `src/app/api/translator/console-logs/stream/route.js`
//! (`data: {json}\n\n` envelopes); emitter/stream plumbing stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Init envelope, only when buffered logs are non-empty
/// (`route.js:27-29`): `None` → nothing enqueued.
pub fn init_frame(buffered: &[Value]) -> Option<String> {
    if buffered.is_empty() {
        return None;
    }
    Some(format!("data: {}\n\n", compact(&json!({"type": "init", "logs": buffered}))))
}

/// Single-line frame (`route.js:34`).
pub fn line_frame(line: &str) -> String {
    format!("data: {}\n\n", compact(&json!({"type": "line", "line": line})))
}

/// Batch frame, skipped for empty/non-array input (`route.js:41`).
pub fn lines_frame(lines: &Value) -> Option<String> {
    match lines.as_array() {
        Some(a) if !a.is_empty() => Some(format!("data: {}\n\n", compact(&json!({"type": "lines", "lines": a})))),
        _ => None,
    }
}

/// Clear frame (`route.js:50`).
pub fn clear_frame() -> String {
    format!("data: {}\n\n", compact(&json!({"type": "clear"})))
}

fn compact(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "null".to_string())
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler (stream IO) stays JS".to_string())
}
