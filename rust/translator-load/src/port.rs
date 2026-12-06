//! Pure validation ported from
//! `src/app/api/translator/load/route.js` (file allowlist);
//! the GET handler's fs IO stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `allowedFiles` (`route.js:12`).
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

/// GET pre-checks (`route.js:8-22`): `{"success": false, "error": …}`
/// (HTTP 400) or `null` when the file may be read. Mirrors the JS
/// `!file` falsy check (empty string counts as missing).
pub fn load_precheck(file: Option<&str>) -> Option<Value> {
    match file {
        None | Some("") => Some(json!({"success": false, "error": "File parameter required"})),
        Some(f) if !ALLOWED_FILES.contains(&f) => {
            Some(json!({"success": false, "error": "Invalid file name"}))
        }
        Some(_) => None,
    }
}

/// GET handler — IO; stays JS.
pub async fn get(request: Value) -> Result<Value, String> {
    let _ = &request;
    Err("js_only: GET route handler (fs IO) stays JS".to_string())
}
