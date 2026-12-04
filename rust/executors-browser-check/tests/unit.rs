//! Hand-written tests for the typed classifier semantics.

use executors_browserExecutableCheck::{is_missing_browser_executable, is_missing_display};

#[test]
fn browser_executable_markers() {
    assert!(is_missing_browser_executable(
        "browserType.launch: Executable doesn't exist at /ms-playwright/chromium"
    ));
    assert!(is_missing_browser_executable("Error: ExecutableNotFound"));
    assert!(is_missing_browser_executable(
        "Looks like Playwright was just installed or updated. Please run: npx playwright install"
    ));
    assert!(is_missing_browser_executable(
        "Chromium distribution 'chrome' is not found. Run playwright install chromium"
    ));
    // case-insensitive
    assert!(is_missing_browser_executable("EXECUTABLE DOESN'T EXIST"));
    // needs BOTH chromium and download
    assert!(!is_missing_browser_executable("chromium sandbox failed"));
    assert!(!is_missing_browser_executable("failed to download assets"));
    assert!(!is_missing_browser_executable("x"));
    assert!(!is_missing_browser_executable(""));
}

#[test]
fn display_markers() {
    assert!(is_missing_display("Missing X server or $DISPLAY"));
    assert!(is_missing_display("xserver connection refused"));
    assert!(is_missing_display(
        "headed browser without a display is not supported"
    ));
    assert!(is_missing_display("check $display env"));
    assert!(!is_missing_display("x"));
    assert!(!is_missing_display(""));
}
