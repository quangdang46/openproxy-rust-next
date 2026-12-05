//! DeepSeek Web SSE "done terminator" guard — real Rust API.
//!
//! Port of the pure, return-value-observable surface of 9router
//! `js/9router/open-sse/executors/deepseek-web-done-terminator.js` as
//! recorded by `oracle.mjs`: `createFinishOnceGuard`'s `finishOnce` and
//! `hasFinished` over an explicit state object. Sockets, timers and the
//! exact `null`-vs-`undefined` distinction of JS properties are not part
//! of that surface; see the divergences below.
//!
//! # Domain behavior
//!
//! `createFinishOnceGuard(finish)` (`deepseek-web-done-terminator.js:14-28`)
//! captures one boolean, `streamFinished`. The first `finishOnce()`
//! flips it and calls `finish()` (swallowing any throw); later calls are
//! no-ops. `hasFinished()` reads the flag. The recordable step over that
//! state is `finishOnceStep`:
//!
//! - `finish_once_step(&GuardState { finished: false })` →
//!   `FinishStep { finished: true, invoked: true }` — the callback is
//!   entered on the transition.
//! - `finish_once_step(&GuardState { finished: true })` →
//!   `FinishStep { finished: true, invoked: false }`.
//! - `has_finished(&state)` reads `finished` without mutating anything.
//!
//! `deepseek-web.js:181-190` installs the guard around the final
//! `stop` + `data: [DONE]` emission; `:327` uses `hasFinished()` to
//! suppress `controller.error(err)` after the stream closed. The
//! `try`/`catch` around `finish()` means the outcome of the callback is
//! not observable through this API: `invoked: true` means entered, not
//! succeeded (`oracle.mjs:18-25`).
//!
//! # Divergences (`INTENTIONAL_CHANGE` candidates)
//!
//! - **Explicit state instead of closures.** The JS guard object owns a
//!   closure and cannot cross the N-API boundary; the caller threads a
//!   `GuardState` value between steps. `FinishStep.finished` is always
//!   `true`, exactly as recorded.
//! - **Plain-JSON truthiness.** `GuardState::from_value` reads only a
//!   literal object member `finished`, applying JS truthiness to plain
//!   JSON: `false`, `null`, `0`, `""`, `[]` are falsy, but `{}` and
//!   `{"$undefined":true}` are truthy objects (the latter is a
//!   rust-anything wire marker, not JS `undefined`; the typed API
//!   treats it as an ordinary object). Non-object inputs, absent
//!   members, `NaN`/`±Infinity` (JSON has no such numbers) and custom
//!   `valueOf`/`toString`/getter objects are outside the typed domain;
//!   the `napi-compat` scaffold retains the full port for them.
//! - **JS-only exports.** `DEEPSEEK_FINISHED_DRAIN_MS` (a const),
//!   `createFinishedDrainScheduler`/`scheduleFinishAfterDrain`/
//!   `clearFinishedDrain`/`isDrainPending` (setTimeout state) and the
//!   executor wiring stay JS (`js_only` in `rust-anything.json`).
//!
//! # Transition artifacts
//!
//! `src/{js,wire,port}.rs` + `src/napi.rs` are compiled only under the
//! non-default `napi-compat` feature so `index.cjs` keeps working
//! during the JS→Rust transition. They are slated for deletion once
//! the JS wrapper is retired (GOAL.md directive 4).
//!
//! `napi-compat` retains the scaffold's `unsafe` buffer access, so
//! `#![forbid(unsafe_code)]` cannot be crate-level until it is deleted.

use serde_json::Value;

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// JS truthiness of a plain JSON value: `false`/`null`/`0`/`NaN`/`""`
/// and empty arrays are falsy; objects (including `{}` and rust-anything
/// wire-marker objects, which the typed API treats as ordinary objects)
/// are truthy.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(_) => true,
    }
}

/// State of one `createFinishOnceGuard` instance, threaded explicitly
/// through the recorded steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuardState {
    /// The captured `streamFinished` flag.
    pub finished: bool,
}

impl GuardState {
    /// Decode a guard state from a plain JSON object, applying JS
    /// truthiness to its `finished` member. Non-objects and missing
    /// members decode to `false`, matching `!!(state && state.finished)`
    /// in `oracle.mjs:20,29`.
    pub fn from_value(state: &Value) -> Self {
        let finished = state
            .as_object()
            .and_then(|o| o.get("finished"))
            .is_some_and(truthy);
        Self { finished }
    }

    /// The JS-shaped state object (`{ finished }`).
    pub fn to_value(&self) -> Value {
        serde_json::json!({ "finished": self.finished })
    }
}

/// Result of one `finishOnce` step: the new flag and whether the
/// callback was entered on this call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FinishStep {
    /// Always `true` after `finishOnce` — the flag is set on the
    /// first call and stays set.
    pub finished: bool,
    /// `true` only on the transition from an unfinished guard. The
    /// callback's own result/throw is not observable here.
    pub invoked: bool,
}

impl FinishStep {
    /// The JS-shaped step result (`{ finished, invoked }`), with key
    /// order matching `oracle.mjs`.
    pub fn to_value(&self) -> Value {
        let mut out = serde_json::Map::new();
        out.insert("finished".into(), Value::Bool(self.finished));
        out.insert("invoked".into(), Value::Bool(self.invoked));
        Value::Object(out)
    }
}

/// One `finishOnce()` step over `state` (`oracle.mjs:18-25`).
///
/// The first call on an unfinished guard flips `finished` and reports
/// `invoked: true`; a guard that has already finished is a no-op. The
/// caller owns the returned state; see [`GuardState`] for why it is
/// explicit rather than captured in a closure.
pub fn finish_once_step(state: &GuardState) -> FinishStep {
    FinishStep {
        finished: true,
        invoked: !state.finished,
    }
}

/// `hasFinished()` over `state` (`oracle.mjs:28-30`) — a pure read.
pub fn has_finished(state: &GuardState) -> bool {
    state.finished
}
