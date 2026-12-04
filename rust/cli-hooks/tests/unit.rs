//! Typed unit tests for `summarize_npm_error`.

use cli_hooks::summarize_npm_error;

#[test]
fn none_and_empty_map_to_unknown_error() {
    assert_eq!(summarize_npm_error(None).unwrap(), "Unknown error");
    assert_eq!(summarize_npm_error(Some("")).unwrap(), "Unknown error");
    assert_eq!(summarize_npm_error(Some("   \n  ")).unwrap(), "Unknown error");
}

#[test]
fn ordered_regex_table_wins() {
    assert_eq!(
        summarize_npm_error(Some("npm ERR! getaddrinfo ENOTFOUND registry")).unwrap(),
        "No internet connection or registry unreachable"
    );
    assert_eq!(
        summarize_npm_error(Some("EACCES: permission denied, open")).unwrap(),
        "Permission denied (check folder permissions)"
    );
    assert_eq!(
        summarize_npm_error(Some("ENOSPC: no space left on device")).unwrap(),
        "Not enough disk space"
    );
    assert_eq!(
        summarize_npm_error(Some("node-gyp ERR! find Python")).unwrap(),
        "Missing build tools (Xcode CLT / Python / VS Build Tools)"
    );
    // "version found" does not match `version…not found` — the npm ERR!
    // capture wins and returns the group text verbatim.
    assert_eq!(
        summarize_npm_error(Some("npm ERR! notarget No matching version found")).unwrap(),
        "notarget No matching version found"
    );
    assert_eq!(
        summarize_npm_error(Some("ETARGET: No matching version found for x")).unwrap(),
        "Package version not found on registry"
    );
}

#[test]
fn fallback_is_last_nonempty_trimmed_line() {
    assert_eq!(
        summarize_npm_error(Some("first line\nsecond line\n")).unwrap(),
        "second line"
    );
    assert_eq!(
        summarize_npm_error(Some("  padded  ")).unwrap(),
        "padded"
    );
}

#[test]
fn npm_err_line_is_captured_and_truncated_to_200_utf16_units() {
    // The capture group excludes the "npm ERR! " prefix; the returned
    // summary is the captured text sliced to 200 UTF-16 code units.
    let long = format!("npm ERR! {}", "x".repeat(500));
    let out = summarize_npm_error(Some(&long)).unwrap();
    assert_eq!(out, "x".repeat(200));

    // The ordered table is checked before the `npm ERR!` capture, so an
    // ETARGET-looking npm line still maps to the table summary.
    assert_eq!(
        summarize_npm_error(Some("npm ERR! ETARGET not found")).unwrap(),
        "Package version not found on registry"
    );
}

#[test]
fn npm_err_capture_returns_group_text() {
    let out = summarize_npm_error(Some("npm ERR! some arbitrary failure")).unwrap();
    assert_eq!(out, "some arbitrary failure");
}
