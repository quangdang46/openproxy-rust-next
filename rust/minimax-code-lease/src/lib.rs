//! MiniMax Code auth-lease client — real-Rust port of
//! `open-sse/services/minimaxCodeLease.js`, migrated off the
//! rust-anything scaffold (the scaffold `port.rs` was 14x
//! `unimplemented!`; the pure protocol subset is now ported for
//! real and corpus-verified).
//!
//! Ported: `isLeaseConnection`, `resolveMcodeDataDir`,
//! `resolveLeaseEndpoint`, `encodeFrame`, `FrameDecoder`.
//! Staying JS (`js_only`): `readCapability` (fs), `requestStatus`/
//! `requestLease` (socket IO), token-manager cache helpers.
//! `src/napi.rs`/`src/wire.rs` stay behind `napi-compat`;
//! `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

pub use port::FrameDecoder;

/// `isLeaseConnection(credentials)`.
pub fn is_lease_connection(credentials: &Value) -> Result<Value, String> {
    port::is_lease_connection(credentials.clone())
}

/// `resolveMcodeDataDir(credentials)`.
pub fn resolve_mcode_data_dir(credentials: &Value) -> Result<Value, String> {
    port::resolve_mcode_data_dir(credentials.clone())
}

/// `resolveLeaseEndpoint(dataDir, platform?)`.
pub fn resolve_lease_endpoint(data_dir: &Value, platform: Option<&Value>) -> Result<Value, String> {
    port::resolve_lease_endpoint(data_dir.clone(), platform.cloned())
}

/// `encodeFrame(value)` -> `{"$buffer": [...]}` wire bytes.
pub fn encode_frame(value: &Value) -> Result<Value, String> {
    port::encode_frame(value.clone())
}

/// `readCapability(dataDir)` — fs-bound; stays JS (`Err`).
pub fn read_capability(data_dir: &Value) -> Result<Value, String> {
    port::read_capability(data_dir.clone())
}
