//! Typed unit tests for `find_tag_blocks`.

use tag_blocks::{find_tag_blocks, TagPattern};

fn pat(source: &str, flags: &str) -> TagPattern {
    TagPattern::new(source, flags)
}

#[test]
fn basic_tool_call_blocks() {
    let blocks = find_tag_blocks(
        "<tool_call>a</tool_call> x <tool_call>b</tool_call>",
        &pat("<tool_call>", ""),
        &pat("</tool_call>", ""),
    )
    .unwrap();
    assert_eq!(blocks.len(), 2);
    assert_eq!(blocks[0].start, 0);
    assert_eq!(blocks[0].end, 24);
    assert_eq!(blocks[0].inner, "a");
    assert_eq!(blocks[1].start, 27);
    assert_eq!(blocks[1].inner, "b");
}

#[test]
fn adjacent_blocks_and_flags() {
    let blocks = find_tag_blocks(
        "<a>1</a><a>2</a>",
        &pat("<a>", "g"),
        &pat("</a>", "g"),
    )
    .unwrap();
    assert_eq!(blocks.len(), 2);
    assert_eq!(blocks[0].inner, "1");
    assert_eq!(blocks[0].end, 8);
    assert_eq!(blocks[1].inner, "2");
}

#[test]
fn case_insensitive_flag() {
    let blocks = find_tag_blocks("<a>1</a>", &pat("<a>", "i"), &pat("</a>", "i")).unwrap();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].inner, "1");
}

#[test]
fn unmatched_open_stops_scan() {
    // An opening tag with no following close ends the scan.
    let blocks = find_tag_blocks(
        "<a>1</a><a>oops",
        &pat("<a>", ""),
        &pat("</a>", ""),
    )
    .unwrap();
    assert_eq!(blocks.len(), 1);
}

#[test]
fn no_blocks_returns_empty() {
    assert!(find_tag_blocks("plain text", &pat("<a>", ""), &pat("</a>", "")).unwrap().is_empty());
}

#[test]
fn invalid_flags_error() {
    let err = find_tag_blocks("x", &pat("<a>", "gg"), &pat("</a>", "")).unwrap_err();
    assert!(err.contains("SyntaxError"), "{err}");
    let err = find_tag_blocks("x", &pat("<a>", "z"), &pat("</a>", "")).unwrap_err();
    assert!(err.contains("SyntaxError"), "{err}");
    // u and v are mutually exclusive.
    let err = find_tag_blocks("x", &pat("<a>", "uv"), &pat("</a>", "")).unwrap_err();
    assert!(err.contains("SyntaxError"), "{err}");
}

#[test]
fn invalid_pattern_error() {
    let err = find_tag_blocks("x", &pat("([", ""), &pat("</a>", "")).unwrap_err();
    assert!(err.contains("SyntaxError"), "{err}");
}

#[test]
fn utf16_offsets_for_astral_text() {
    // Emoji is 2 UTF-16 units; offsets must count code units, not chars.
    let text = "😀<a>x</a>";
    let blocks = find_tag_blocks(text, &pat("<a>", ""), &pat("</a>", "")).unwrap();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].start, 2); // after the surrogate pair
    assert_eq!(blocks[0].inner, "x");
}
