//! Typed tests; expectations pinned to `cases.jsonl` rows.

use cli_utils::{combo_model_id, format_bytes, format_date, format_number, get_relative_time, mask_key, truncate};
use serde_json::json;

#[test]
fn combo_model_id_number_is_null() {
    // Corpus row: comboModelId(0) -> null
    assert_eq!(combo_model_id(&json!(0)).unwrap(), serde_json::Value::Null);
}

#[test]
fn truncate_short_and_infinite() {
    // Corpus rows: truncate("abc", -Infinity encoded) -> "..."
    let out = truncate("abc".into(), f64::NEG_INFINITY).unwrap();
    assert!(out.ends_with("..."), "out={out}");
}

#[test]
fn mask_key_short_is_stars() {
    // Corpus row: maskKey("strasse" with ß) -> "***" (short key)
    let units = mask_key("straße".into()).unwrap();
    assert_eq!(String::from_utf16_lossy(&units), "***");
}

#[test]
fn invalid_dates_and_number_formats() {
    // Corpus rows: formatDate("Hello World") -> "Invalid Date";
    // formatNumber(Infinity) -> "∞"; formatBytes(-1) -> "0 B";
    // getRelativeTime("straße") -> "Invalid Date"
    assert_eq!(format_date(&json!("Hello World")).unwrap(), "Invalid Date");
    assert_eq!(format_number(f64::INFINITY).unwrap(), "∞");
    assert_eq!(format_bytes(-1.0).unwrap(), "0 B");
    assert_eq!(get_relative_time(&json!("straße")).unwrap(), "Invalid Date");
}
