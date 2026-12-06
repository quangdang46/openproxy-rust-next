//! JS bindings for `open-sse/utils/claudeCloaking.js` — the pure slice:
//! extractClaudeSessionIdFromUserId, cloakClaudeTools, decloakToolNames,
//! decloakStreamChunk. applyCloaking stays JS-side.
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
                let out = crate::port::$rust(&parse_arg(&a0)?)?;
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
                let out = crate::port::$rust(&parse_arg(&a0)?, &parse_arg(&a1)?)?;
                js_bridge::js::to_json(&out)
            })
        }
    };
}

json_fn1!(
    extract_claude_session_id_from_user_id,
    "extractClaudeSessionIdFromUserId"
);
json_fn1!(cloak_claude_tools, "cloakClaudeTools");
json_fn2!(decloak_tool_names, "decloakToolNames");
json_fn2!(decloak_stream_chunk, "decloakStreamChunk");
