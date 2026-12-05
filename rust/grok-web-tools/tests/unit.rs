//! Typed unit tests for the two converted grok-web-tools exports.

use grok_web_tools_rs::{has_open_tool_call_markup, strip_client_tool_manifest};

#[test]
fn open_markup_regex_paths() {
    // Trailing partial `<tool` / `<tool_call` opener.
    assert!(has_open_tool_call_markup("hello <tool"));
    assert!(has_open_tool_call_markup("hello <tool_call"));
    assert!(has_open_tool_call_markup("x <tool_call attr=1"));
    // Unterminated <tool_call … (anything but `>` may follow).
    assert!(has_open_tool_call_markup("<tool_call {\"name\":"));
    assert!(has_open_tool_call_markup("<tool_call\nmultiline"));
    // Not at end → no match.
    assert!(!has_open_tool_call_markup("<tool_call x> rest"));
    assert!(!has_open_tool_call_markup("<tool other>"));
    assert!(!has_open_tool_call_markup(""));
    assert!(!has_open_tool_call_markup("plain text"));
}

#[test]
fn open_markup_includes_fallback() {
    // Closed block: regex needs the tag at END; includes sees both
    // needles → false.
    assert!(!has_open_tool_call_markup("<tool_call>{}</tool_call>"));
    // Open without close → true.
    assert!(has_open_tool_call_markup("<tool_call>{}"));
    // Close without open → false.
    assert!(!has_open_tool_call_markup("</tool_call>"));
    // `<tool_callx>` is not the needle.
    assert!(!has_open_tool_call_markup("<tool_callx>"));
}

#[test]
fn strip_manifest_basic() {
    // Marker with no following blank line → cut to end.
    assert_eq!(
        strip_client_tool_manifest("before CLIENT_TOOLS: stuff after"),
        "before"
    );
    // Blank line terminates the block; remainder kept (inner space
    // before the cut is NOT trimmed — trim only touches the ends).
    assert_eq!(
        strip_client_tool_manifest("A CLIENT_TOOLS: xyz\n\nB"),
        "A \n\nB"
    );
    // Marker at start.
    assert_eq!(
        strip_client_tool_manifest("CLIENT_TOOLS: xyz\n\nreply"),
        "reply"
    );
    // No marker → trimmed passthrough.
    assert_eq!(strip_client_tool_manifest("  hi  "), "hi");
    assert_eq!(strip_client_tool_manifest(""), "");
    // Only first marker is removed.
    assert_eq!(
        strip_client_tool_manifest("CLIENT_TOOLS: one\n\nCLIENT_TOOLS: two\n\nend"),
        "CLIENT_TOOLS: two\n\nend"
    );
    // `\r\n\r\n` contains no literal `\n\n` — JS lookahead is literal,
    // so the block runs to end of text.
    assert_eq!(
        strip_client_tool_manifest("A CLIENT_TOOLS: x\r\n\r\nB"),
        "A"
    );
}

#[test]
fn strip_manifest_js_trim_set() {
    // U+FEFF is JS-trimmable.
    assert_eq!(strip_client_tool_manifest("\u{feff}hi\u{feff}"), "hi");
    // U+0085 NEL is NOT in the JS trim set.
    assert_eq!(strip_client_tool_manifest("\u{85}hi\u{85}"), "\u{85}hi\u{85}");
    // U+200B zero-width space is not whitespace either.
    assert_eq!(strip_client_tool_manifest("\u{200b}hi"), "\u{200b}hi");
}
