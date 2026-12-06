//! Pure core of `src/app/api/auth/reset-password/route.js`: the
//! route has NO password validation — POST takes no body and
//! clears the stored hash (`route.js:6-9`). The only pure logic is
//! the update payload and success response. `updateSettings` (DB
//! IO; in JS this is also the guard-enforced local-only check)
//! stays JS.

#![forbid(unsafe_code)]

use serde_json::{json, Value};

/// Update payload (`route.js:8`): `{ password: null }`.
pub fn reset_password_update() -> Value {
    json!({"password": null})
}

/// Success response (`route.js:9`): `{ success: true }`. Never
/// returns the default literal (`route.js:5`).
pub fn reset_password_success() -> Value {
    json!({"success": true})
}

/// POST handler — IO; stays JS.
pub async fn post() -> Result<Value, String> {
    Err("js_only: POST route handler (DB IO) stays JS".to_string())
}
