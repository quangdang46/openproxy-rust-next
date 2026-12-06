//! Pure path/response shaping ported from
//! `src/app/api/oauth/xiaomi-mimo/auto-import/route.js`
//! (`getCandidatePaths` over explicit platform/env params, and the
//! auth.json response branches); fs reads and the Desktop passToken
//! read stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// `getCandidatePaths()` (`route.js:25-47`) with `platform`/`env`
/// as parameters (JS reads `process.platform`/`process.env.APPDATA`).
/// Paths use `/` joining here; the JS `path.join` separator is
/// platform-defined and the caller maps if needed.
pub fn candidate_paths(home: &str, platform: &str, appdata: Option<&str>) -> Vec<String> {
    let mut paths = vec![format!("{home}/.local/share/mimocode/auth.json")];
    if platform == "win32" {
        let app_data = match appdata {
            Some(v) if !v.is_empty() => v.to_string(),
            _ => format!("{home}/AppData/Roaming"),
        };
        paths.push(format!("{app_data}/Xiaomi MiMo/auth.json"));
    }
    if platform == "darwin" {
        paths.push(format!("{home}/Library/Application Support/mimocode/auth.json"));
    }
    paths
}

/// Not-found error body (`route.js:67-72`): candidates joined by `\n`.
pub fn not_found_body(candidates: &[String]) -> Value {
    json!({
        "found": false,
        "error": format!(
            "Xiaomi MiMo Desktop auth file not found. Checked:\n{}\n\nMake sure Xiaomi MiMo Desktop is installed and you are signed in.",
            candidates.join("\n")
        ),
    })
}

/// auth.json response shaping (`route.js:85-104,123-132`): returns
/// the found body, or the `found:false` error body. The passToken
/// fields come from the caller (JS `readDesktopPassToken`, IO).
pub fn shape_found_response(auth: &Value, source: &str, pass_token: Option<&Value>) -> Value {
    let xiaomi = auth.get("xiaomi");
    let key_present = xiaomi
        .and_then(|x| x.get("key"))
        .is_some_and(|k| !matches!(k, Value::Null | Value::Bool(false)) && k.as_str().is_none_or(|s| !s.is_empty()));
    if xiaomi.is_none() || !key_present {
        return json!({
            "found": false,
            "error": "No Xiaomi credentials found in auth.json. Please sign in to Xiaomi MiMo Desktop.",
        });
    }
    let xiaomi = xiaomi.unwrap();
    // String(key).trim() (:94)
    let key = match xiaomi.get("key") {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    };
    if !key.starts_with("sk-") {
        return json!({
            "found": false,
            "error": "Xiaomi key does not appear to be a valid API key (expected sk- prefix).",
        });
    }
    let metadata = xiaomi.get("metadata").filter(|m| m.is_object());
    let uid = metadata
        .and_then(|m| m.get("uid"))
        .filter(|v| !matches!(v, Value::Null | Value::Bool(false)))
        .cloned()
        .unwrap_or(Value::Null);
    let base_url = metadata
        .and_then(|m| m.get("base_url"))
        .filter(|v| !matches!(v, Value::Null | Value::Bool(false)) && v.as_str().is_none_or(|s| !s.is_empty()))
        .cloned()
        .unwrap_or_else(|| Value::String("https://api.xiaomimimo.com/v1".to_string()));
    let (mimo_pass_token, mimo_user_id, mimo_c_user_id) = match pass_token {
        Some(pt) => (
            pt.get("passToken").cloned().unwrap_or(Value::Null),
            pt.get("userId").cloned().unwrap_or(Value::Null),
            pt.get("cUserId").cloned().unwrap_or(Value::Null),
        ),
        None => (Value::Null, Value::Null, Value::Null),
    };
    json!({
        "found": true,
        "apiKey": key,
        "uid": uid,
        "baseUrl": base_url,
        "source": source,
        "mimoPassToken": mimo_pass_token,
        "mimoUserId": mimo_user_id,
        "mimoCUserId": mimo_c_user_id,
    })
}

/// Invalid-JSON / missing-key error bodies (`route.js:79-91`).
pub fn invalid_json_body() -> Value {
    json!({"found": false, "error": "auth.json is not valid JSON. Please sign in to Xiaomi MiMo Desktop again."})
}

/// GET handler — fs IO; stays JS.
pub async fn get(stdout: &mut String) -> Result<Value, String> {
    let _ = &stdout;
    Err("js_only: GET route handler (fs IO) stays JS".to_string())
}
