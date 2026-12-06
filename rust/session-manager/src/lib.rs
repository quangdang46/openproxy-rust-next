//! Session identity — Antigravity/Codex-style session ids.
//!
//! Real-Rust port of `open-sse/utils/sessionManager.js`, migrated off
//! the rust-anything JS-semantics scaffold. The implementation lives in
//! [`port`] (pure Rust: `serde_json::Value` + `js-bridge` helpers +
//! `sha2`/`rand`); `src/{js,utf16}.rs` are thin re-exports of the shared
//! `js-bridge` helpers the port was written against and graduated to the
//! implementation (same pattern as `rust/kiro-session-replay`).
//!
//! Exports (JS name → typed API):
//! - `deriveSessionId(connectionId)` → [`derive_session_id`] —
//!   `&str` in, `String` out. Falsy/empty → generated binary-style id;
//!   truthy → per-connection stored id (module-level `runtimeSessionStore`,
//!   1000-entry FIFO).
//! - `generateBinaryStyleId()` → [`generate_binary_style_id`] —
//!   `crypto.randomUUID() + Date.now()` shape.
//! - `clearSessionStore()` → [`clear_session_store`] — JS returns
//!   `undefined`; the typed API returns `()`.
//! - `resolveSessionIdentity({headers, body, connectionId, workspaceId,
//!   scope})` → [`resolve_session_identity`] — client-supplied session
//!   headers first, then assistant-text-hash sessions, workspaceId, or a
//!   derived/ephemeral id → `{sessionId, ephemeral}`.
//! - `resolveSessionId(opts)` → [`resolve_session_id`] — same resolution,
//!   returning only the id (`Value`, `null` when unresolved).
//! - `resolveContinuationId({sessionId, connectionId, scope, ephemeral})`
//!   → [`resolve_continuation_id`] — continuation-store id or fresh
//!   `crypto.randomUUID()` when `ephemeral`.
//! - `captureSessionId(body, credentials, connectionId, scope?)`
//!   → [`capture_session_id`] — builds the opts object and resolves.
//! - `toNumericSessionId(sessionId)` → [`to_numeric_session_id`] —
//!   integer-like ids pass through; others → `-<sha256[:8] as u64>>`.
//!
//! Object-shaped arguments stay `serde_json::Value` (heterogeneous wire
//! JSON, plan §2.3). JS `undefined` arguments are represented by
//! `js_bridge::js::undefined()` — the port's destructure treats it as the
//! JS default `{}`; `null` reproduces the destructure TypeError.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (487 cases, sequential — the
//! module-level stores carry state across cases like the JS recording)
//! under the pinned clock/seed from `pinned.json`
//! (`RUST_ANYTHING_NOW_MS=1700000000000`, `RUST_ANYTHING_SEED=1`,
//! per-case `RUST_ANYTHING_CASE`); `tests/unit.rs` covers the domain
//! semantics.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`$undefined`/`$num`/`$utf16` wire markers inside `Value` args are
//!   honored** by the port (it graduated with the JS-semantics helpers
//!   it needs; plain-JSON callers never produce them).
//! - **`capture_session_id`'s `scope: Option<&str>`** — JS `null` and
//!   absent both arrive as `None` (the JS wrapper's wire boundary cannot
//!   distinguish them; only the `${scope}` template inside an
//!   assistant-hash key is affected — documented in `port.rs`).
//! - **Non-string `connectionId` for `deriveSessionId`** is rejected by
//!   the JS bridge before reaching Rust; the typed `&str` API matches
//!   that contract. [`derive_session_id_value`] accepts arbitrary JSON
//!   for internal/other-format callers.
//! - **The 30-minute TTL sweeps** run on a background thread (JS
//!   `setInterval` approximation); `clear_session_store` covers test
//!   isolation.
//!
//! ## Transition artifacts
//!
//! `src/wire.rs` + the inline `napi_bridge` module below are the
//! rust-anything N-API/binary-wire transition glue, compiled only under
//! the non-default `napi-compat` feature so `index.cjs` /
//! `open-sse/utils/sessionManager.js` keep working during the
//! JS→Rust transition. They are slated for deletion — see the feature
//! comment in `Cargo.toml`.

use serde_json::Value;

pub mod port;
/// `deriveSessionId(connectionId)` — see module docs. Empty string is
/// falsy in JS → generated binary-style id.
pub fn derive_session_id(connection_id: &str) -> Result<String, String> {
    port::derive_session_id(connection_id.to_string())
}

/// `deriveSessionId` for arbitrary JSON values — internally any truthy
/// value is a `Map` key; the dedicated JS export only accepts strings.
pub fn derive_session_id_value(connection_id: &Value) -> Result<String, String> {
    port::derive_session_id_value(connection_id)
}

/// `generateBinaryStyleId()`.
pub fn generate_binary_style_id() -> Result<String, String> {
    port::generate_binary_style_id()
}

/// `clearSessionStore()` — JS returns `undefined`; the typed API
/// returns `()`.
pub fn clear_session_store() {
    let _ = port::clear_session_store();
}

/// `resolveSessionIdentity(props)` — `props` is the destructured
/// `{headers, body, connectionId, workspaceId, scope}` object; pass
/// `js_bridge::js::undefined()` for a missing argument, `Value::Null`
/// reproduces the destructure TypeError.
pub fn resolve_session_identity(props: &Value) -> Result<Value, String> {
    port::resolve_session_identity(props.clone())
}

/// `resolveSessionId(opts)` — same resolution returning only the id.
pub fn resolve_session_id(opts: &Value) -> Result<Value, String> {
    port::resolve_session_id(opts.clone())
}

/// `resolveContinuationId(props)` — `{sessionId, connectionId, scope,
/// ephemeral}`.
pub fn resolve_continuation_id(props: &Value) -> Result<Value, String> {
    port::resolve_continuation_id(props.clone())
}

/// `captureSessionId(body, credentials, connectionId, scope?)`.
pub fn capture_session_id(
    body: &Value,
    credentials: &Value,
    connection_id: &Value,
    scope: Option<&str>,
) -> Result<Value, String> {
    port::capture_session_id(
        body.clone(),
        credentials.clone(),
        connection_id.clone(),
        scope.map(str::to_string),
    )
}

/// `toNumericSessionId(sessionId)`.
pub fn to_numeric_session_id(session_id: &Value) -> Result<Value, String> {
    port::to_numeric_session_id(session_id.clone())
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

/// `deriveSessionId`.
#[napi(js_name = "deriveSessionId")]
pub fn derive_session_id(connection_id: Option<String>) -> napi::Result<String> {
    run(move || {
        // `undefined`/`null` -> falsy -> generateBinaryStyleId (JS `!connectionId`).
        // Non-string truthy ids remain unsupported over the String boundary.
        let v = match connection_id {
            Some(s) => serde_json::Value::String(s),
            None => js_bridge::js::undefined(),
        };
        let out = port::derive_session_id_value(&v)?;
        Ok(out)
    })
}

/// `generateBinaryStyleId`.
#[napi(js_name = "generateBinaryStyleId")]
pub fn generate_binary_style_id() -> napi::Result<String> {
    run(move || {
        let out = port::generate_binary_style_id()?;
        Ok(out)
    })
}

/// `clearSessionStore`.
#[napi(js_name = "clearSessionStore")]
pub fn clear_session_store() -> napi::Result<String> {
    run(move || {
        let out = port::clear_session_store()?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveSessionIdentity`.
#[napi(js_name = "resolveSessionIdentity")]
pub fn resolve_session_identity(arg0: String) -> napi::Result<String> {
    run(move || {
        let arg0 = js_bridge::js::from_json(&arg0)?;
        let out = port::resolve_session_identity(arg0)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveSessionId`.
#[napi(js_name = "resolveSessionId")]
pub fn resolve_session_id(opts: String) -> napi::Result<String> {
    run(move || {
        let opts = js_bridge::js::from_json(&opts)?;
        let out = port::resolve_session_id(opts)?;
        js_bridge::js::to_json(&out)
    })
}

/// `resolveContinuationId`.
#[napi(js_name = "resolveContinuationId")]
pub fn resolve_continuation_id(arg0: String) -> napi::Result<String> {
    run(move || {
        let arg0 = js_bridge::js::from_json(&arg0)?;
        let out = port::resolve_continuation_id(arg0)?;
        js_bridge::js::to_json(&out)
    })
}

/// `captureSessionId`.
#[napi(js_name = "captureSessionId")]
pub fn capture_session_id(
    body: String,
    credentials: String,
    connection_id: String,
    scope: Option<String>,
) -> napi::Result<String> {
    run(move || {
        let body = js_bridge::js::from_json(&body)?;
        let credentials = js_bridge::js::from_json(&credentials)?;
        let connection_id = js_bridge::js::from_json(&connection_id)?;
        let out = port::capture_session_id(body, credentials, connection_id, scope)?;
        js_bridge::js::to_json(&out)
    })
}

/// `toNumericSessionId`.
#[napi(js_name = "toNumericSessionId")]
pub fn to_numeric_session_id(session_id: String) -> napi::Result<String> {
    run(move || {
        let session_id = js_bridge::js::from_json(&session_id)?;
        let out = port::to_numeric_session_id(session_id)?;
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

/// `deriveSessionId` over the binary wire.
#[napi(js_name = "deriveSessionIdWire")]
pub fn derive_session_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let connection_id: String = r.string16()?;
        let out = &port::derive_session_id(connection_id)?;
        w.string16(out);
        Ok(())
    })
}

/// `generateBinaryStyleId` over the binary wire.
#[napi(js_name = "generateBinaryStyleIdWire")]
pub fn generate_binary_style_id_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::generate_binary_style_id()?;
        w.string16(out);
        Ok(())
    })
}

static S_CLEAR_SESSION_STORE_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `clearSessionStore` over the binary wire.
#[napi(js_name = "clearSessionStoreWire")]
pub fn clear_session_store_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::clear_session_store()?;
        js_bridge::wire::write_value(w, out, &S_CLEAR_SESSION_STORE_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_SESSION_IDENTITY_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Obj(&[
    ("sessionId", js_bridge::wire::Schema::Str16),
    ("ephemeral", js_bridge::wire::Schema::Bool),
]);

/// `resolveSessionIdentity` over the binary wire.
#[napi(js_name = "resolveSessionIdentityWire")]
pub fn resolve_session_identity_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let arg0: serde_json::Value = js_bridge::wire::read_dyn(r)?;
        let out = &port::resolve_session_identity(arg0)?;
        js_bridge::wire::write_value(w, out, &S_RESOLVE_SESSION_IDENTITY_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_SESSION_ID_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `resolveSessionId` over the binary wire.
#[napi(js_name = "resolveSessionIdWire")]
pub fn resolve_session_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let opts: serde_json::Value = js_bridge::wire::read_dyn(r)?;
        let out = &port::resolve_session_id(opts)?;
        js_bridge::wire::write_value(w, out, &S_RESOLVE_SESSION_ID_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_CONTINUATION_ID_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `resolveContinuationId` over the binary wire.
#[napi(js_name = "resolveContinuationIdWire")]
pub fn resolve_continuation_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let arg0: serde_json::Value = js_bridge::wire::read_dyn(r)?;
        let out = &port::resolve_continuation_id(arg0)?;
        js_bridge::wire::write_value(w, out, &S_RESOLVE_CONTINUATION_ID_OUT)?;
        Ok(())
    })
}

static S_CAPTURE_SESSION_ID_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_CAPTURE_SESSION_ID_1: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_CAPTURE_SESSION_ID_2: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_CAPTURE_SESSION_ID_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `captureSessionId` over the binary wire.
#[napi(js_name = "captureSessionIdWire")]
pub fn capture_session_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = js_bridge::wire::read_value(r, &S_CAPTURE_SESSION_ID_0)?;
        let credentials: serde_json::Value = js_bridge::wire::read_value(r, &S_CAPTURE_SESSION_ID_1)?;
        let connection_id: serde_json::Value = js_bridge::wire::read_value(r, &S_CAPTURE_SESSION_ID_2)?;
        let scope: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::capture_session_id(body, credentials, connection_id, scope)?;
        js_bridge::wire::write_value(w, out, &S_CAPTURE_SESSION_ID_OUT)?;
        Ok(())
    })
}

static S_TO_NUMERIC_SESSION_ID_0: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;
static S_TO_NUMERIC_SESSION_ID_OUT: js_bridge::wire::Schema = js_bridge::wire::Schema::Dyn;

/// `toNumericSessionId` over the binary wire.
#[napi(js_name = "toNumericSessionIdWire")]
pub fn to_numeric_session_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let session_id: serde_json::Value = js_bridge::wire::read_value(r, &S_TO_NUMERIC_SESSION_ID_0)?;
        let out = &port::to_numeric_session_id(session_id)?;
        js_bridge::wire::write_value(w, out, &S_TO_NUMERIC_SESSION_ID_OUT)?;
        Ok(())
    })
}
}
