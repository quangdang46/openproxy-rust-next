//! Hand-written tests for the version helpers. `get_claude_cli_version`
//! depends on process env (`CLAUDE_CLI_VERSION`) and module state, so it
//! is covered by the recorded replay + a smoke assertion here.

use claude_cli_version::{
    DEFAULT_CLAUDE_CLI_FALLBACK, compare_claude_cli_versions, get_claude_cli_version,
    is_claude_cli_version, pinned_claude_cli_version, set_claude_cli_current,
    set_claude_cli_fallback,
};

#[test]
fn version_format() {
    assert!(is_claude_cli_version("2.1.322"));
    assert!(is_claude_cli_version("0.0.0"));
    assert!(is_claude_cli_version("10.20.30"));
    assert!(!is_claude_cli_version("2.1"));
    assert!(!is_claude_cli_version("2.1.3.4"));
    assert!(!is_claude_cli_version("2..3"));
    assert!(!is_claude_cli_version("2.1.x"));
    assert!(!is_claude_cli_version(""));
    assert!(!is_claude_cli_version("v2.1.3"));
}

#[test]
fn version_compare() {
    assert_eq!(compare_claude_cli_versions("2.1.322", "2.1.322"), 0);
    assert_eq!(compare_claude_cli_versions("2.1.9", "2.1.10"), -1);
    assert_eq!(compare_claude_cli_versions("2.2.0", "2.1.99"), 1);
    assert_eq!(compare_claude_cli_versions("10.0.0", "9.9.9"), 1);
    assert_eq!(compare_claude_cli_versions("1.0.0", "1.0.0"), 0);
}

#[test]
fn fallback_is_default() {
    assert_eq!(DEFAULT_CLAUDE_CLI_FALLBACK, "2.1.322");
}

// Stateful API: `set_claude_cli_fallback` / `set_claude_cli_current` /
// `get_claude_cli_version` share one Mutex, mirroring the JS module state.
// Single test fn so the mutations stay ordered; skipped when the
// CLAUDE_CLI_VERSION env pin is set (the pin always wins).
#[test]
fn stateful_version_api() {
    if pinned_claude_cli_version().is_some() {
        return;
    }
    // Starts at the default; a lower/invalid fallback never lowers it.
    set_claude_cli_fallback("1.0.0");
    set_claude_cli_fallback("not-a-version");
    assert_eq!(get_claude_cli_version(), "2.1.322");
    // A greater valid version raises the floor.
    set_claude_cli_fallback("3.0.0");
    assert_eq!(get_claude_cli_version(), "3.0.0");
    // `current` wins only when it beats the fallback.
    set_claude_cli_current("9.9.9");
    assert_eq!(get_claude_cli_version(), "9.9.9");
    set_claude_cli_current("1.0.0");
    assert_eq!(get_claude_cli_version(), "3.0.0");
}
