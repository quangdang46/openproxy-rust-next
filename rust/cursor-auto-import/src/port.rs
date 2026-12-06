//! Pure helper ported from
//! `src/app/api/oauth/cursor/auto-import/route.js` (`normalize`,
//! three identical copies at `:65,90,121`); token extraction
//! (sqlite/exec IO) stays JS.

#![forbid(unsafe_code)]

use serde_json::Value;

/// `normalize(value)`: non-strings pass through; a string that
/// JSON-parses to a string unwraps one level; anything else
/// (parse failure, non-string JSON) stays as-is.
pub fn normalize(value: &Value) -> Value {
    let Some(s) = value.as_str() else {
        return value.clone();
    };
    match serde_json::from_str::<Value>(s) {
        Ok(Value::String(inner)) => Value::String(inner),
        _ => value.clone(),
    }
}

/// CLI variant (`route.js:121`): trims first, then the same unwrap.
pub fn normalize_trimmed(raw: &str) -> String {
    let trimmed = raw.trim();
    match serde_json::from_str::<Value>(trimmed) {
        Ok(Value::String(inner)) => inner,
        _ => trimmed.to_string(),
    }
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (IO) stays JS".to_string())
}
