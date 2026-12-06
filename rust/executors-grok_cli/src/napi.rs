//! NAPI bindings for `open-sse/executors/grok-cli.js`, preserved
//! verbatim from the rust-anything scaffold for the `napi-compat`
//! transition feature. Regenerate-era code — do not extend; this module
//! is scheduled for deletion with the feature (see `Cargo.toml`).

use napi_derive::napi;

use crate::port;
use js_bridge::wire;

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

/// `countGrokCliUserTurns`.
#[napi(js_name = "countGrokCliUserTurns")]
pub fn count_grok_cli_user_turns(input: String) -> napi::Result<String> {
    run(move || {
        let input = js_bridge::js::from_json(&input)?;
        let out = port::count_grok_cli_user_turns(input)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveGrokCliTurnIdx`.
#[napi(js_name = "resolveGrokCliTurnIdx")]
pub fn resolve_grok_cli_turn_idx(
    session_id: String,
    input: String,
    request_key: String,
) -> napi::Result<String> {
    run(move || {
        let session_id = js_bridge::js::from_json(&session_id)?;
        let input = js_bridge::js::from_json(&input)?;
        let request_key = js_bridge::js::from_json(&request_key)?;
        let out = port::resolve_grok_cli_turn_idx(session_id, input, request_key)?;
        js_bridge::js::to_json(&out)
    })
}

/// `_getGrokCliTurnStoreSize`.
#[napi(js_name = "_getGrokCliTurnStoreSize")]
pub fn _get_grok_cli_turn_store_size() -> napi::Result<String> {
    run(move || {
        let out = port::_get_grok_cli_turn_store_size()?;
        js_bridge::js::to_json(&out)
    })
}

/// `normalizeGrokCliEffort`.
#[napi(js_name = "normalizeGrokCliEffort")]
pub fn normalize_grok_cli_effort(value: String) -> napi::Result<String> {
    run(move || {
        let value = js_bridge::js::from_json(&value)?;
        let out = port::normalize_grok_cli_effort(value)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveGrokCliSessionId`.
#[napi(js_name = "resolveGrokCliSessionId")]
pub fn resolve_grok_cli_session_id(credentials: String, body: String) -> napi::Result<String> {
    run(move || {
        let credentials = js_bridge::js::from_json(&credentials)?;
        let body = js_bridge::js::from_json(&body)?;
        let out = port::resolve_grok_cli_session_id(credentials, body)?;
        js_bridge::js::to_json(&out)
    })
}

/// `normalizeGrokCliInput`.
#[napi(js_name = "normalizeGrokCliInput")]
pub fn normalize_grok_cli_input(body: String) -> napi::Result<String> {
    run(move || {
        let mut body = js_bridge::js::from_json(&body)?;
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::normalize_grok_cli_input(&mut body) {
                Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
                Err(e) => (js_bridge::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        after.insert(
            "0".to_string(),
            serde_json::to_value(&body).map_err(|e| e.to_string())?,
        );
        js_bridge::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": String::new() }),
        )
    })
}

// ---- the binary wire ------------------------------------------------------------------------

type WireBuffers = (
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint32Array,
);

thread_local! {
    static WIRE: std::cell::RefCell<Option<WireBuffers>> = const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument, result and argument-length buffers `index.cjs` uses.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    mut len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        if let Some((_, _, old)) = w.as_mut() {
            // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
            let old = unsafe { old.as_mut() };
            if let Some(owner) = old.get_mut(1) {
                *owner = 0;
            }
        }
        // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
        if let Some(owner) = unsafe { len.as_mut() }.get_mut(1) {
            *owner = 1;
        }
        *w = Some((input, output, len));
    });
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output, _)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads the argument bytes (`wLen[0]` of them), runs `f`, and writes its result; a negative
/// return is the size of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    f: impl FnOnce(&mut js_bridge::wire::Reader, &mut js_bridge::wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = js_bridge::wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut js_bridge::wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: js_bridge::wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(js_bridge::wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = js_bridge::wire::Writer::default();
                m.string16(&e.reason);
                // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
                let out = unsafe { output.as_mut() };
                if m.0.len() > out.len() {
                    return Err(e);
                }
                out[..m.0.len()].copy_from_slice(&m.0);
                return Ok(f64::INFINITY);
            }
            Ok(()) => {}
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        keep(w);
        Ok(n as f64)
    })
}

static S_COUNT_GROK_CLI_USER_TURNS_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_COUNT_GROK_CLI_USER_TURNS_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `countGrokCliUserTurns` over the binary wire.
#[napi(js_name = "countGrokCliUserTurnsWire")]
pub fn count_grok_cli_user_turns_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let input: serde_json::Value = js_bridge::wire::read_value(r, &S_COUNT_GROK_CLI_USER_TURNS_0)?;
        let out = &port::count_grok_cli_user_turns(input)?;
        js_bridge::wire::write_value(w, out, &S_COUNT_GROK_CLI_USER_TURNS_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_GROK_CLI_EFFORT_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_NORMALIZE_GROK_CLI_EFFORT_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `normalizeGrokCliEffort` over the binary wire.
#[napi(js_name = "normalizeGrokCliEffortWire")]
pub fn normalize_grok_cli_effort_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = js_bridge::wire::read_value(r, &S_NORMALIZE_GROK_CLI_EFFORT_0)?;
        let out = &port::normalize_grok_cli_effort(value)?;
        js_bridge::wire::write_value(w, out, &S_NORMALIZE_GROK_CLI_EFFORT_OUT)?;
        Ok(())
    })
}
