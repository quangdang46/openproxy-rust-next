//! The Rust port of `open-sse/executors/opencode.js`.
//!
//! Every function in this module is `js_only` (see `rust-anything.json`):
//! `generateSessionId`/`stableSessionId` read `crypto.randomBytes` +
//! `Date.now`, `translateSessionId`/`forgetOpencodeSession` hold a
//! module-level `Map` plus `setInterval` cleanup, and `OpenCodeExecutor`
//! performs the upstream fetch/stream IO. None of that crosses the JSON
//! wire, so the bindings return `Err` and the JS originals stay in charge.

#![forbid(unsafe_code)]

/// Port of `generateSessionId` (`open-sse/executors/opencode.js:101`).
pub fn generate_session_id(
    timestamp: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = &timestamp;
    Err("js_only: generateSessionId — unstableRandom (crypto.randomBytes) + Date.now + module counter — nondeterministic/stateful; stays JS".into())
}

/// Port of `translateSessionId` (`open-sse/executors/opencode.js:128`).
pub fn translate_session_id(
    session_id: serde_json::Value,
    client_tool: Option<String>,
) -> Result<serde_json::Value, String> {
    let _ = (&session_id, &client_tool);
    Err("js_only: translateSessionId — module translatedOpencodeSessions Map + Date.now + unstableRandom + setInterval — mutable module state; stays JS".into())
}

/// Port of `stableSessionId` (`open-sse/executors/opencode.js:194`).
pub fn stable_session_id(credentials: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &credentials;
    Err("js_only: stableSessionId — derives from credentials + unstableRandom — nondeterministic; stays JS".into())
}

/// Port of `forgetOpencodeSession` (`open-sse/executors/opencode.js:216`).
pub fn forget_opencode_session(session_id: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &session_id;
    Err("js_only: forgetOpencodeSession — mutates the module translatedOpencodeSessions Map — module state cannot cross; stays JS".into())
}
