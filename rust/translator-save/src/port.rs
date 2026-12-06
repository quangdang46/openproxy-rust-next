//! Pure validation ported from
//! `src/app/api/translator/save/route.js` (body checks + file
//! allowlist); the POST handler's fs IO stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `allowedFiles` (`route.js:13`, same list as load).
pub const ALLOWED_FILES: &[&str] = &[
    "1_req_client.json",
    "2_req_source.json",
    "3_req_openai.json",
    "4_req_target.json",
    "5_res_provider.txt",
    "6_res_openai.txt",
    "7_res_client.txt",
    "7_res_client.json",
];

/// POST pre-checks (`route.js:8-20`): `{"success": false, "error": …}`
/// or `null` when the write may proceed. `content === undefined`
/// (absent) fails; `null`/empty string are writable in JS.
pub fn save_precheck(body: &Value) -> Option<Value> {
    let file = body.get("file");
    let file_ok = file.is_some_and(|f| match f {
        Value::Null | Value::Bool(false) => false,
        Value::String(s) => !s.is_empty(),
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        _ => true,
    });
    if !file_ok || !body.as_object().is_some_and(|o| o.contains_key("content")) {
        return Some(json!({"success": false, "error": "File and content required"}));
    }
    let name = file.and_then(Value::as_str).unwrap_or_default();
    if !ALLOWED_FILES.contains(&name) {
        return Some(json!({"success": false, "error": "Invalid file name"}));
    }
    None
}

/// POST handler — IO; stays JS.
pub async fn post(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: POST route handler (fs IO) stays JS".to_string())
}
