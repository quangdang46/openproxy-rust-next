//! Typed API for `open-sse/executors/index.js` — the specialized-executor
//! registry lookup.
//!
//! # Crate layout
//!
//! - The functions below are the supported, typed Rust API (default
//!   build). `port` stays compiled unconditionally: it is the verified
//!   pure-Rust engine (no napi dependencies) and owns the key tables the
//!   typed API reads — see `docs/migration/real-crate-migration.md` §6a /
//!   the `web-tools` precedent.
//! - `js`/`utf16` are the wire-marker/UTF-16 helpers `port` needs.
//! - `wire` + `napi` exist only under the non-default `napi-compat`
//!   feature — the transition bridge for `index.cjs` (GOAL.md directive 4).
//!
//! # Domain notes
//!
//! `hasSpecializedExecutor(provider)` is `!!executors[provider]` — a
//! property lookup that also sees `Object.prototype` members, so
//! `"toString"`, `"constructor"`, `"__proto__"`, … all answer `true`.
//! The JS original coerces `provider` with `ToPropertyKey` (numbers,
//! booleans, `null`, arrays and objects all stringify); the typed `&str`
//! API covers the real domain — provider ids are strings. Non-string JS
//! inputs are a documented divergence.
//!
//! `getExecutor` returns live executor class instances and mutates
//! `defaultCache` — stays JS-side (`js_only` in `rust-anything.json`).

pub mod js;
pub mod port;
pub mod utf16;

#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// The own keys of the `executors` map literal
/// (`open-sse/executors/index.js:38-92`) — every provider id that has a
/// specialized executor.
pub const SPECIALIZED_EXECUTORS: &[&str] = port::SPECIALIZED_EXECUTORS;

/// `Object.prototype` members the `executors[provider]` lookup also sees.
pub const OBJECT_PROTOTYPE_PROPS: &[&str] = port::OBJECT_PROTOTYPE_PROPS;

/// `hasSpecializedExecutor(provider)` — `!!executors[provider]`.
///
/// `true` for every [`SPECIALIZED_EXECUTORS`] id AND for
/// [`OBJECT_PROTOTYPE_PROPS`] members (`"toString"`, `"constructor"`,
/// `"__proto__"`, …), matching JS prototype-chain property lookup.
pub fn has_specialized_executor(provider: &str) -> bool {
    SPECIALIZED_EXECUTORS.contains(&provider) || OBJECT_PROTOTYPE_PROPS.contains(&provider)
}
