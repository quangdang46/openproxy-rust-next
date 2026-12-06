//! Kiro session replay — `applyKiroSessionReplay` /
//! `clearKiroSessionReplayStore`.
//!
//! Real-Rust port of `open-sse/utils/kiroSessionReplay.js`, migrated
//! off the rust-anything JS-semantics scaffold. Kiro cacheability:
//! freeze the first user message per session, replay it as history
//! head on later turns, inject volatile time context only into the
//! current turn.
//!
//! - [`apply_kiro_session_replay`] takes the destructured props object
//!   (`{conversationId, connectionId, modelId, systemPrompt,
//!   contentPrefix, currentContentPrefix, history, currentMessage}` —
//!   all optional, JS defaults apply) and returns
//!   `{history, currentMessage, replayed}`.
//! - [`clear_kiro_session_replay_store`] empties the session store
//!   (JS returns `undefined`; the typed API returns `()`).
//!
//! The session store is process-global state (a `Mutex`ed map with
//! FIFO eviction at 5000 entries and lazy 2h TTL on access — the JS
//! `setInterval` cleanup is approximated), matching the JS module-level
//! `sessionStartStore`. Callers that need isolation must call
//! [`clear_kiro_session_replay_store`] first.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (26 cases, sequential — store
//! state carries across cases exactly like the JS recording);
//! `tests/unit.rs` covers the replay/first-turn/eviction paths.
//!
//! Documented divergences from the JS original
//! (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Errors are `String`s** carrying the JS message (the
//!   destructure TypeError on `null`, `history.findIndex is not a
//!   function`, etc.).
//! - **`$undefined`/`$utf16`/`$num` wire markers** inside props are
//!   honored by the port (JS `undefined` defaults, UTF-16 strings);
//!   plain-JSON callers simply never produce them.
//! - **TTL uses wall-clock `SystemTime`** — same source as JS
//!   `Date.now()`.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust (`serde_json` + `js-bridge`)
//! and graduated to the implementation. `src/wire.rs` + the inline
//! `napi_bridge` module below are the rust-anything N-API/binary-wire
//! transition glue, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/utils/kiroSessionReplay.js` keep working
//! during the JS→Rust transition. They are slated for deletion — see
//! the feature comment in `Cargo.toml`.

use serde_json::Value;

pub mod port;
/// `applyKiroSessionReplay(props)` — see module docs.
///
/// `props` is the single destructured argument; `null` reproduces
/// the JS destructure TypeError, any other non-object behaves like
/// `{}` (JS default).
pub fn apply_kiro_session_replay(props: &Value) -> Result<Value, String> {
    port::apply_kiro_session_replay(props.clone())
}

/// `clearKiroSessionReplayStore()` — JS returns `undefined`; the
/// typed API returns `()`.
pub fn clear_kiro_session_replay_store() {
    let _ = port::clear_kiro_session_replay_store();
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------
//
// Everything below is the rust-anything JS↔Rust scaffold kept ONLY so
// `index.cjs` / the JS adapter keep working during the transition
// (GOAL.md directive 4). Pure-Rust consumers (other crates' `port` modules)
// depend on this crate without the feature and never link the napi layer —
// that also avoids the shared `rustAnythingWireInit` export collision when
// several crates are compiled into one cdylib.

#[cfg(feature = "napi-compat")]
mod napi_bridge {
    use napi_derive::napi;

    use crate::{port, wire};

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

/// `applyKiroSessionReplay`.
#[napi(js_name = "applyKiroSessionReplay")]
pub fn apply_kiro_session_replay(arg0: String) -> napi::Result<String> {
    run(move || {
        let arg0 = js_bridge::js::from_json(&arg0)?;
        let out = port::apply_kiro_session_replay(arg0)?;
        js_bridge::js::to_json(&out)
    })
}

/// `clearKiroSessionReplayStore`.
#[napi(js_name = "clearKiroSessionReplayStore")]
pub fn clear_kiro_session_replay_store() -> napi::Result<String> {
    run(move || {
        let out = port::clear_kiro_session_replay_store()?;
        js_bridge::js::to_json(&out)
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
    len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| *w.borrow_mut() = Some((input, output, len)));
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

static S_APPLY_KIRO_SESSION_REPLAY_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `applyKiroSessionReplay` over the binary wire.
#[napi(js_name = "applyKiroSessionReplayWire")]
pub fn apply_kiro_session_replay_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let arg0: serde_json::Value = js_bridge::wire::read_dyn(r)?;
        let out = &port::apply_kiro_session_replay(arg0)?;
        js_bridge::wire::write_value(w, out, &S_APPLY_KIRO_SESSION_REPLAY_OUT)?;
        Ok(())
    })
}

static S_CLEAR_KIRO_SESSION_REPLAY_STORE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `clearKiroSessionReplayStore` over the binary wire.
#[napi(js_name = "clearKiroSessionReplayStoreWire")]
pub fn clear_kiro_session_replay_store_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::clear_kiro_session_replay_store()?;
        js_bridge::wire::write_value(w, out, &S_CLEAR_KIRO_SESSION_REPLAY_STORE_OUT)?;
        Ok(())
    })
}
}
