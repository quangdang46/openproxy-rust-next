//! The Rust port of `rust/executors-deepseek-web-done-terminator/oracle.mjs`.
//!
//! Ported: `finishOnceStep`, `hasFinished` — the `createFinishOnceGuard`
//! state machine (explicit-state form; the JS closure object itself cannot
//! cross the bridge).
//! js_only: `createFinishedDrainScheduler` and friends (setTimeout state),
//! `DEEPSEEK_FINISHED_DRAIN_MS` (const).
//!
//! Compiled only under `napi-compat`; the default build exposes the typed
//! `GuardState`/`FinishStep` API in `lib.rs`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

/// JS truthiness of a JSON value.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !(o.len() == 1 && o.contains_key("$undefined")),
    }
}

/// Port of `finishOnceStep` (`oracle.mjs`): JS truthiness of `state.finished`
/// decides the transition; first call reports `invoked: true`.
pub fn finish_once_step(state: Value) -> Result<Value, String> {
    let finished = match &state {
        Value::Object(o) => o.get("finished").map(truthy).unwrap_or(false),
        _ => false,
    };
    let mut out = Map::new();
    out.insert("finished".to_string(), json!(true));
    out.insert("invoked".to_string(), json!(!finished));
    Ok(Value::Object(out))
}

/// Port of `hasFinished` (`oracle.mjs`): JS truthiness of `state.finished`.
pub fn has_finished(state: Value) -> Result<Value, String> {
    let finished = match &state {
        Value::Object(o) => o.get("finished").map(truthy).unwrap_or(false),
        _ => false,
    };
    Ok(json!(finished))
}
