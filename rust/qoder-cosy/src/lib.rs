//! Qoder COSY request signing — real-Rust port of
//! `open-sse/shared/qoder/cosy.js` (`generateMachineId`,
//! `deriveMachineId`, `buildCosyHeaders`), migrated off the
//! rust-anything JS-semantics scaffold.
//!
//! Semantics: AES-128-CBC (key=IV) + RSA PKCS#1 v1.5 + MD5 signature +
//! 19-header map. Nondeterminism (`crypto.randomUUID` / `Date.now` /
//! RSA padding) is entropy-injected via the trailing `entropy`
//! argument `{"now", "uuids", "rsaBytes"}` consumed in JS order
//! (see `port.rs`); absent entropy falls back to OS entropy.
//! Recorded-case verification: `tests/recorded.rs` replays the
//! 305-case `cases.jsonl` corpus (157 recorded JS throws);
//! `tests/unit.rs` pins corpus-derived expectations.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates):
//! - **`Value` at the boundary**: JS accepts arbitrary values
//!   (`body: Buffer|Uint8Array|string`, `creds` object, …) with full
//!   JS coercion; args/results stay `&Value`/`Value` here, `Err`
//!   carries the JS error message verbatim.
//! - Callable `toString`/`valueOf`/`Symbol.toPrimitive` and faithful
//!   `Date` args cannot cross the wire (see `port.rs` header).
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` graduated to the implementation (the
//! typed API delegates to `port::`); `src/wire.rs` + `src/napi.rs`
//! are the N-API/binary-wire transition glue behind the
//! non-default `napi-compat` feature. `js-bridge` stays a plain
//! dependency because `port.rs` uses its JS-semantics helpers.
//! Slated for deletion — see the feature comment in `Cargo.toml`.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `generateMachineId()` → machine-id string (entropy uuid).
pub fn generate_machine_id(entropy: Option<&Value>) -> Result<Value, String> {
    port::generate_machine_id(entropy.cloned())
}

/// `deriveMachineId(seed)` → deterministic machine-id string.
pub fn derive_machine_id(seed: &Value, entropy: Option<&Value>) -> Result<Value, String> {
    port::derive_machine_id(seed.clone(), entropy.cloned())
}

/// `buildCosyHeaders(body, requestUrl, creds)` → COSY header map.
pub fn build_cosy_headers(
    body: &Value,
    request_url: &Value,
    creds: &Value,
    entropy: Option<&Value>,
) -> Result<Value, String> {
    port::build_cosy_headers(
        body.clone(),
        request_url.clone(),
        creds.clone(),
        entropy.cloned(),
    )
}
