//! Windsurf executor helpers — real-Rust port of 9router `open-sse/executors/windsurf.js`.
//!
//! Migrated off the rust-anything JS-semantics scaffold onto the typed
//! v0.2.0 API pattern: `src/{js,utf16,port}.rs` are pure Rust
//! (`serde_json` domain) and graduated to the implementation — the
//! typed functions below delegate to `port::` directly.
//! `src/wire.rs` + `src/napi.rs` are the rust-anything N-API /
//! binary-wire transition glue, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. They are slated for deletion — see the feature
//! comment in `Cargo.toml`.
//!
//! Boundary convention: request/response payloads are
//! `&serde_json::Value` because the JS originals accept arbitrary
//! parsed JSON and apply full JS coercion (`?.`, truthiness,
//! `String()`, `Number()`). Wire-marker objects
//! (`{"$undefined":…}`, `{"$num":…}`, `{"$utf16":…}`,
//! `{"$bytes":…}`, …) are honored by the port exactly like plain
//! JSON — recorded marker cases replay through the same boundary.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus through the typed API;
//! `tests/unit.rs` covers the domain rules.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust and ARE the implementation.
//! `src/wire.rs` + `src/napi.rs` are the rust-anything N-API /
//! binary-wire transition glue behind `napi-compat`.

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;



/// Decode a `{"$bytes":[…]}` marker (the recorder's `Uint8Array`
/// form) into raw bytes — inverse of the wire encoding the port emits
/// for `grpcWebFrame`'s `Uint8Array` return.
fn bytes_from_marker(out: Value, f: &str) -> Result<Vec<u8>, String> {
    let o = out.as_object().ok_or_else(|| {
        format!("{f}: expected {{\"$bytes\":…}} marker, got {out}")
    })?;
    if o.len() != 1 {
        return Err(format!("{f}: expected {{\"$bytes\":…}} marker, got {out}"));
    }
    let arr = o
        .get("$bytes")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{f}: malformed $bytes marker"))?;
    arr.iter()
        .map(|b| {
            b.as_u64()
                .and_then(|n| u8::try_from(n).ok())
                .ok_or_else(|| format!("{f}: $bytes element out of range"))
        })
        .collect()
}

/// `resolveWsModelId(model)` → the resolved model id (echoes the
/// input for unmapped models).
///
/// Port of `resolveWsModelId` (`open-sse/executors/windsurf.js`).
pub fn resolve_ws_model_id(model: &Value) -> Result<Value, String> {
    port::resolve_ws_model_id(model.clone())
}

/// `grpcWebFrame(payload)` → the gRPC-web frame bytes (the JS
/// original returns a `Uint8Array`; the typed API returns `Vec<u8>`).
///
/// Port of `grpcWebFrame` (`open-sse/executors/windsurf.js`).
pub fn grpc_web_frame(payload: &Value) -> Result<Vec<u8>, String> {
    bytes_from_marker(port::grpc_web_frame(payload.clone())?, "grpc_web_frame")
}

/// `decodeCompletionChunk(buf)` → `{kind, …}` decoded chunk.
///
/// Port of `decodeCompletionChunk` (`open-sse/executors/windsurf.js`).
/// `buf` accepts the same shapes the port does: a byte array or a
/// `{"$bytes":[…]}` marker.
pub fn decode_completion_chunk(buf: &Value) -> Result<Value, String> {
    port::decode_completion_chunk(buf.clone())
}
