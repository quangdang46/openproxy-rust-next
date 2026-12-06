//! Expectations from `open-sse/utils/debugLog.js`.

use debug_log::{format_line, is_dev, ts};

#[test]
fn ts_pads_parts() {
    // debugLog.js:5-7: hour12 false, 2-digit hour/minute/second
    assert_eq!(ts(9, 5, 3), "09:05:03");
    assert_eq!(ts(23, 59, 59), "23:59:59");
    assert_eq!(ts(0, 0, 0), "00:00:00");
}

#[test]
fn is_dev_from_env() {
    // debugLog.js:3: NODE_ENV !== "production"
    assert!(is_dev(None));
    assert!(is_dev(Some("development")));
    assert!(!is_dev(Some("production")));
}

#[test]
fn line_shape() {
    // debugLog.js:11: `[${ts()}] 🐛 [DBG:${tag}] ${msg}`; disabled → nothing (debugLog.js:10)
    assert_eq!(format_line("auth", "hello", "09:05:03", true), "[09:05:03] \u{1f41b} [DBG:auth] hello");
    assert_eq!(format_line("auth", "hello", "09:05:03", false), "");
}
