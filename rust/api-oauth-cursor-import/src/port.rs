//! Pure validation/response shaping ported from
//! `src/app/api/oauth/cursor/import/route.js`; the token validation
//! (`CursorService`) and DB write stay JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// POST validation (`route.js:17-29`).
pub fn validate_import_input(body: &Value) -> Result<(String, String), Value> {
    match body.get("accessToken") {
        Some(Value::String(_)) => {}
        _ => return Err(json!({"error": "Access token is required", "status": 400})),
    }
    match body.get("machineId") {
        Some(Value::String(_)) => {}
        _ => return Err(json!({"error": "Machine ID is required", "status": 400})),
    }
    Ok((
        body.get("accessToken").and_then(Value::as_str).unwrap().trim().to_string(),
        body.get("machineId").and_then(Value::as_str).unwrap().trim().to_string(),
    ))
}

/// POST DB-payload shaping (`route.js:43-57`) over caller-supplied
/// validated fields (token validation + DB write stay JS).
/// `expiresAtMs` = `now_ms + tokenData.expiresIn*1000` (`:48`).
pub fn build_connection_payload(
    token_data: &Value,
    user_info: Option<&Value>,
    now_ms: i64,
) -> Value {
    let email = user_info
        .and_then(|u| u.get("email"))
        .filter(|v| !matches!(v, Value::Null))
        .cloned()
        .unwrap_or(Value::Null);
    let user_id = user_info.and_then(|u| u.get("userId")).cloned().unwrap_or(Value::Null);
    let expires_in = token_data.get("expiresIn").and_then(Value::as_f64).unwrap_or(0.0);
    json!({
        "provider": "cursor",
        "authType": "oauth",
        "accessToken": token_data.get("accessToken").cloned().unwrap_or(Value::Null),
        "refreshToken": Value::Null,
        "expiresAtMs": now_ms + (expires_in * 1000.0) as i64,
        "email": email,
        "providerSpecificData": {
            "machineId": token_data.get("machineId").cloned().unwrap_or(Value::Null),
            "authMethod": "imported",
            "provider": "Imported",
            "userId": user_id,
        },
        "testStatus": "active",
    })
}

/// POST success body (`route.js:59-66`).
pub fn success_body(connection: &Value) -> Value {
    json!({"success": true, "connection": {
        "id": connection.get("id").cloned().unwrap_or(Value::Null),
        "provider": connection.get("provider").cloned().unwrap_or(Value::Null),
        "email": connection.get("email").cloned().unwrap_or(Value::Null),
    }})
}

/// GET instructions body (`route.js:81-99`); `instructions` comes
/// from `CursorService.getTokenStorageInstructions()` (JS).
pub fn instructions_body(instructions: &Value) -> Value {
    json!({
        "provider": "cursor",
        "method": "import_token",
        "instructions": instructions,
        "requiredFields": [
            {"name": "accessToken", "label": "Access Token", "description": "From cursorAuth/accessToken in state.vscdb", "type": "textarea"},
            {"name": "machineId", "label": "Machine ID", "description": "From storage.serviceMachineId in state.vscdb", "type": "text"},
        ],
    })
}

/// POST handler — network/DB IO; stays JS.
pub async fn post(request: Value, stdout: &mut String) -> Result<Value, String> {
    let _ = (&request, &stdout);
    Err("js_only: POST route handler (network/DB IO) stays JS".to_string())
}

/// GET handler — service call; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (service call) stays JS".to_string())
}
