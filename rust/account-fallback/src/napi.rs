//! JS bindings for `open-sse/services/accountFallback.js` — all 14 function
//! exports. `MODEL_LOCK_PREFIX`/`MODEL_LOCK_ALL` stay JS-side literals.
//! Time-dependent exports take a trailing `now` (epoch ms) injected by the
//! JS adapter via `Date.now()`.
//!
//! Transition-only module — compiled exclusively under the `napi-compat`
//! cargo feature (see src/lib.rs docs and Cargo.toml).

use napi_derive::napi;
use serde_json::Value;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

fn parse_arg(s: &str) -> Result<Value, String> {
    js_bridge::js::from_json(s)
}

macro_rules! json_fn1 {
    ($rust:ident, $js:literal) => {
        #[napi(js_name = $js)]
        pub fn $rust(a0: String) -> napi::Result<String> {
            run(move || {
                let out = crate::port::$rust(parse_arg(&a0)?)?;
                js_bridge::js::to_json(&out)
            })
        }
    };
}

macro_rules! json_fn2 {
    ($rust:ident, $js:literal) => {
        #[napi(js_name = $js)]
        pub fn $rust(a0: String, a1: String) -> napi::Result<String> {
            run(move || {
                let out = crate::port::$rust(parse_arg(&a0)?, parse_arg(&a1)?)?;
                js_bridge::js::to_json(&out)
            })
        }
    };
}

macro_rules! json_fn3 {
    ($rust:ident, $js:literal) => {
        #[napi(js_name = $js)]
        pub fn $rust(a0: String, a1: String, a2: String) -> napi::Result<String> {
            run(move || {
                let out = crate::port::$rust(parse_arg(&a0)?, parse_arg(&a1)?, parse_arg(&a2)?)?;
                js_bridge::js::to_json(&out)
            })
        }
    };
}

macro_rules! json_fn4 {
    ($rust:ident, $js:literal) => {
        #[napi(js_name = $js)]
        pub fn $rust(a0: String, a1: String, a2: String, a3: String) -> napi::Result<String> {
            run(move || {
                let out = crate::port::$rust(
                    parse_arg(&a0)?,
                    parse_arg(&a1)?,
                    parse_arg(&a2)?,
                    parse_arg(&a3)?,
                )?;
                js_bridge::js::to_json(&out)
            })
        }
    };
}

json_fn1!(get_quota_cooldown, "getQuotaCooldown");
json_fn4!(check_fallback_error, "checkFallbackError");
json_fn2!(is_account_unavailable, "isAccountUnavailable");
json_fn2!(get_unavailable_until, "getUnavailableUntil");
json_fn2!(
    get_earliest_rate_limited_until,
    "getEarliestRateLimitedUntil"
);
json_fn2!(format_retry_after, "formatRetryAfter");
json_fn1!(get_model_lock_key, "getModelLockKey");
json_fn3!(is_model_lock_active, "isModelLockActive");
json_fn2!(get_earliest_model_lock_until, "getEarliestModelLockUntil");
json_fn3!(build_model_lock_update, "buildModelLockUpdate");
json_fn1!(build_clear_model_locks_update, "buildClearModelLocksUpdate");
json_fn3!(filter_available_accounts, "filterAvailableAccounts");
json_fn1!(reset_account_state, "resetAccountState");
json_fn4!(apply_error_state, "applyErrorState");
