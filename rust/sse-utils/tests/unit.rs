//! Typed unit tests for `fmt_think` and `mask_key`.

use utils_rs::{ThinkMode, fmt_think, mask_key};

#[test]
fn fmt_think_modes() {
    assert_eq!(fmt_think(Some(&ThinkMode::Disabled)).as_deref(), Some("off"));
    assert_eq!(fmt_think(Some(&ThinkMode::Auto)).as_deref(), Some("auto"));
    assert_eq!(
        fmt_think(Some(&ThinkMode::Level("high".to_string()))).as_deref(),
        Some("high")
    );
    assert_eq!(fmt_think(None), None);
}

#[test]
fn fmt_think_budget_threshold() {
    // >= 1000 → "{Math.round(b/1000)}k"
    assert_eq!(
        fmt_think(Some(&ThinkMode::Budget(10_000.0))).as_deref(),
        Some("10k")
    );
    assert_eq!(
        fmt_think(Some(&ThinkMode::Budget(1_500.0))).as_deref(),
        Some("2k") // Math.round(1.5) = 2
    );
    assert_eq!(
        fmt_think(Some(&ThinkMode::Budget(1_000.0))).as_deref(),
        Some("1k")
    );
    // < 1000 → raw `${budget}`
    assert_eq!(
        fmt_think(Some(&ThinkMode::Budget(999.0))).as_deref(),
        Some("999")
    );
    assert_eq!(
        fmt_think(Some(&ThinkMode::Budget(500.5))).as_deref(),
        Some("500.5")
    );
    assert_eq!(
        fmt_think(Some(&ThinkMode::Budget(0.0))).as_deref(),
        Some("0")
    );
}

#[test]
fn mask_key_short_and_empty() {
    for k in ["", "a", "1234567", "🔑abcde"] {
        // 🔑 is 2 UTF-16 units + 5 = 7 < 8.
        assert_eq!(mask_key(k), "***", "key {k:?}");
    }
}

#[test]
fn mask_key_long() {
    assert_eq!(mask_key("sk-1234567890abcdef"), "sk-1...cdef");
    assert_eq!(mask_key("12345678"), "1234...5678");
    // Exactly 8 units still masks (head and tail may overlap in content).
    assert_eq!(mask_key("abcdefgh"), "abcd...efgh");
}

#[test]
fn mask_key_utf16_semantics() {
    // 🔑 = 2 UTF-16 units; total 2+7 = 9 units → masked.
    // head = units[..4] = 🔑 + 'a','b'; tail = last 4 units = 'd'..'g'.
    assert_eq!(mask_key("🔑abcdefg"), "🔑ab...defg");
    // Boundary inside a surrogate pair degrades to U+FFFD (JS would
    // emit a lone surrogate — unrepresentable in Rust String).
    // "ab🔑cdefgh": units a,b,🔑hi,🔑lo,c,d,e,f,g,h = 10 units;
    // head units[..4] ends on 🔑lo? units: [a,b,hi,lo,c,...] → first4 = a,b,hi,lo → valid pair.
    // Use "abc🔑defgh": units a,b,c,hi,lo,d,e,f,g,h = 10;
    // head[..4] = a,b,c,hi → lone high surrogate → U+FFFD.
    let masked = mask_key("abc🔑defgh");
    assert!(masked.starts_with("abc\u{FFFD}"), "got {masked:?}");
    assert!(masked.ends_with("...efgh"), "got {masked:?}");
}
