//! Pure core ported from
//! `src/app/api/cli-tools/all-statuses/route.js`
//! (`STATUS_GETTERS` keys + the `Object.fromEntries` assembly);
//! the per-tool GET calls (fs/exec IO) stay JS.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

/// `STATUS_GETTERS` keys in declaration order (`route.js:28`).
pub const STATUS_TOOL_IDS: &[&str] = &[
    "claude", "codex", "opencode", "droid", "openclaw", "hermes", "cowork", "cline", "kilo",
    "deepseek-tui", "jcode", "grok-build", "devin", "pi", "omp", "crush", "forge", "smelt",
    "codewhale",
];

/// `Object.fromEntries(entries)` (`route.js:58`): later values
/// overwrite earlier ones; key order follows first insertion.
pub fn from_entries(entries: &[(String, Value)]) -> Value {
    let mut map = Map::new();
    for (k, v) in entries {
        map.insert(k.clone(), v.clone());
    }
    Value::Object(map)
}

/// GET handler — IO; stays JS.
pub async fn get() -> Result<Value, String> {
    Err("js_only: GET route handler (per-tool status IO) stays JS".to_string())
}
