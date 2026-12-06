//! Pure helpers ported from `open-sse/utils/debugLog.js` (`ts()`
//! formatting over broken-down time parts, the `isDev` env check and
//! the log-line shape); the `console.log` side effect and the clock
//! read stay JS — parts are passed in.

#![forbid(unsafe_code)]

/// `ts()` (`debugLog.js:5-7`): `HH:MM:SS` with each part padded to 2
/// digits (`hour12: false`, `"2-digit"` hour/minute/second). Parts
/// come from the caller, who reads the clock.
pub fn ts(hours: u32, minutes: u32, seconds: u32) -> String {
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

/// `isDev` (`debugLog.js:3`): `process.env.NODE_ENV !== "production"`
/// over the env string passed in (missing env → dev).
pub fn is_dev(node_env: Option<&str>) -> bool {
    node_env != Some("production")
}

/// The line `dbg` prints (`debugLog.js:11`):
/// `` `[${ts()}] 🐛 [DBG:${tag}] ${msg}` `` — the bug emoji is U+1F41B
/// followed by a space. Returns the empty string when disabled
/// (`debugLog.js:10`).
pub fn format_line(tag: &str, msg: &str, time: &str, enabled: bool) -> String {
    if !enabled {
        return String::new();
    }
    format!("[{time}] \u{1f41b} [DBG:{tag}] {msg}")
}

/// `dbg` — stays JS (console side effect gated on NODE_ENV module state).
pub fn dbg(tag: serde_json::Value, msg: serde_json::Value, stdout: &mut String) -> Result<(), String> {
    let _ = (&tag, &msg, stdout);
    Err("js_only: dbg — console side effect (console.log) gated on NODE_ENV module state — stays JS".into())
}
