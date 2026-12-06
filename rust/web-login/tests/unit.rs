//! Expectations from `route.js:57-62,77`.

use serde_json::json;
use web_login::{duplicate_web_login_rows, existing_web_login_row, web_login_rows};

fn rows() -> Vec<serde_json::Value> {
    vec![
        json!({"id": "1", "email": "a@x", "updatedAt": "2026-01-01T00:00:00Z", "providerSpecificData": {"authMethod": "web-login"}}),
        json!({"id": "2", "email": "a@x", "updatedAt": "2026-06-01T00:00:00Z", "providerSpecificData": {"authMethod": "web-login"}}),
        json!({"id": "3", "email": "b@x", "providerSpecificData": {"authMethod": "oauth"}}),
        json!({"id": "4", "email": "a@x", "providerSpecificData": {"authMethod": "web-login"}}),
    ]
}

#[test]
fn filter_and_sort_desc() {
    let sorted = web_login_rows(&rows());
    assert_eq!(sorted.len(), 3);
    assert_eq!(sorted[0]["id"], json!("2"));
    assert_eq!(sorted[1]["id"], json!("1"));
}

#[test]
fn existing_match_rules() {
    let sorted = web_login_rows(&rows());
    assert_eq!(existing_web_login_row(&sorted, "a@x").unwrap()["id"], json!("2"));
    assert!(existing_web_login_row(&sorted, "zz@x").is_none());
    assert!(existing_web_login_row(&sorted, "").is_none());
    let single = vec![json!({"id": "9"})];
    assert_eq!(existing_web_login_row(&single, "").unwrap()["id"], json!("9"));
}

#[test]
fn duplicates_excluding_kept() {
    let sorted = web_login_rows(&rows());
    let dups = duplicate_web_login_rows(&sorted, &json!("2"), "a@x");
    let ids: Vec<_> = dups.iter().map(|d| d["id"].as_str().unwrap()).collect();
    assert_eq!(ids, vec!["1", "4"]);
    assert!(duplicate_web_login_rows(&sorted, &json!("2"), "").is_empty());
}
