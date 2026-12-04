//! AWS Signature Version 4 request signing — `escapeUri` /
//! `signAwsRequest`.
//!
//! Real-Rust port of `open-sse/utils/awsSigv4.js`, migrated off the
//! rust-anything JS-semantics scaffold.
//!
//! - [`escape_uri`] — `encodeURIComponent` semantics restricted to
//!   RFC3986 unreserved `[A-Za-z0-9-._~]` (plus `!'()*` escaped, net
//!   effect identical). Returns the percent-encoded `String`.
//! - [`sign_aws_request`] — takes the destructured props object
//!   `{method, url, headers, body, region, service, credentials:
//!   {accessKeyId, secretAccessKey, sessionToken?}, date,
//!   doubleEncodePath}` and returns the headers object to send:
//!   the input headers (canonical order preserved) plus `host`,
//!   `x-amz-date`, optional `x-amz-security-token`, and
//!   `Authorization`. Query strings in `url` are rejected.
//!
//! `date` accepts a `$date` wire marker (ISO string) or any value
//! coercible like JS `new Date(v)`; `body` accepts string/bytes
//! markers for hashing.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (61 cases);
//! `tests/unit.rs` covers escape + a deterministic sign.
//!
//! Documented divergences from the JS original
//! (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`escape_uri` takes `&Value`** (JS coerces via ToString) and
//!   returns `String` (the Ok result is always a string). Lone
//!   surrogates — only expressible via the `$utf16` wire marker —
//!   reproduce the JS `URIError: URI malformed`.
//! - **`sign_aws_request` takes/returns `Value`.** The props bag and
//!   the header map are dynamic JSON (arbitrary header names, marker
//!   values for dates/bytes); errors are `String`s carrying the JS
//!   `"TypeError: …"`/`"Error: …"`/`"URIError: …"` message.
//! - **`new Date()` default** uses the real wall clock when `date`
//!   is absent/`undefined`, exactly like JS.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust (`serde_json` + `js-bridge` +
//! `sha2`/`hmac`/`chrono`) and graduated to the implementation.
//! `src/wire.rs` + `src/napi.rs` are the rust-anything N-API/
//! binary-wire transition glue, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/utils/awsSigv4.js` keep working during the
//! JS→Rust transition. They are slated for deletion — see the feature
//! comment in `Cargo.toml`.

use serde_json::Value;

pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;

/// `escapeUri(value)` — percent-encode everything outside
/// `[A-Za-z0-9-._~]`.
///
/// `value` is coerced like JS `encodeURIComponent`'s ToString; the
/// `$utf16` marker can carry lone surrogates which raise
/// `URIError: URI malformed`.
pub fn escape_uri(value: &Value) -> Result<String, String> {
    match port::escape_uri(value.clone())? {
        Value::String(s) => Ok(s),
        _ => unreachable!("escape_uri always returns a string"),
    }
}

/// `signAwsRequest(props)` — see module docs. Returns the headers
/// object (input headers + `host`/`x-amz-date`/`Authorization`, plus
/// `x-amz-security-token` when `credentials.sessionToken` is truthy).
pub fn sign_aws_request(props: &Value) -> Result<Value, String> {
    port::sign_aws_request(props.clone())
}
