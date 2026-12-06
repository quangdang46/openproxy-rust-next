//! Typed tests for `sse-antigravity-quota`; expectations pinned to `cases.jsonl` rows.

use sse_antigravity_quota::{get_antigravity_model_family, get_antigravity_model_quota};
use serde_json::json;
#[test]
fn family_of_array_is_null() {
    // Corpus row 1: getAntigravityModelFamily([]) -> null
    assert_eq!(get_antigravity_model_family(&json!([])).unwrap(), serde_json::Value::Null);
}
#[test]
fn quota_of_scalar_inputs_is_null() {
    // Corpus row: getAntigravityModelQuota(0, true) -> null
    assert_eq!(get_antigravity_model_quota(&json!(0), &json!(true)).unwrap(), serde_json::Value::Null);
}

