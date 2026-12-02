//! Qoder request-body WAF-bypass encoding — `qoderEncodeBody`.
//!
//! Real-Rust port of 9router `open-sse/shared/qoder/encoding.js`,
//! migrated off the rust-anything JS-semantics scaffold. Reference
//! behavior: the JS wrapper at
//! `js/9router/open-sse/shared/qoder/encoding.js` (algorithm ported from
//! qoder2api's `QoderEncoding.java` via CLIProxyAPIPlus).
//!
//! The encoded body must be sent with `&Encode=1` appended to the URL so
//! the server decodes in reverse; the obfuscation keeps Alibaba Cloud
//! WAF from pattern-matching the plaintext request body.
//!
//! Algorithm (infallible, deterministic):
//! 1. Standard base64-encode the input bytes (with `=` padding).
//! 2. Split the base64 text into thirds `a = len/3` and reorder as
//!    `[last a chars][middle][first a chars]`.
//! 3. Substitute every base64-alphabet character through a custom
//!    64-character alphabet; `=` maps to `$`.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (200 cases) through
//! [`qoder_encode_body`].
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Byte input.** JS accepts `Buffer`/`Uint8Array`/`string`/array-like
//!   and coerces via `Buffer.from` (UTF-8 for strings, ToUint8 element
//!   coercion for arrays). The typed API takes `&[u8]` — callers pass
//!   `s.as_bytes()` for strings or raw bytes; array-like coercion is
//!   unrepresentable (the two recorded array cases are replayed through
//!   a coercion harness in `tests/recorded.rs`).
//! - **Type errors.** Non-bytes JS inputs (`null`, objects, numbers,
//!   booleans) throw a `Buffer.from` TypeError — unrepresentable; the
//!   typed function cannot fail.
//! - **`$buffer`/`$bytes` markers** are `index.cjs` wire artifacts, not
//!   domain inputs.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` / `js/9router/open-sse/shared/qoder/encoding.js`
//! keep working during the JS→Rust transition. The scaffold is slated for
//! deletion — see the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free and uses no JS-semantics helpers.
// The `napi-compat` transition module (src/napi.rs) retains the
// scaffold's `unsafe` buffer access, so the crate cannot carry
// `#![forbid(unsafe_code)]` until that feature is deleted.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

/// Standard base64 alphabet — index into [`QODER_CUSTOM_ALPHABET`].
const QODER_STD_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Custom substitution alphabet, verbatim from the JS original.
pub const QODER_CUSTOM_ALPHABET: &[u8; 64] =
    b"_doRTgHZBKcGVjlvpC,@aFSx#DPuNJme&i*MzLOEn)sUrthbf%Y^w.(kIQyXqWA!";

/// std alphabet char -> custom alphabet char (`None` = keep as-is).
fn s2c(c: u8) -> Option<u8> {
    if c == b'=' {
        return Some(b'$');
    }
    QODER_STD_ALPHABET
        .iter()
        .position(|&x| x == c)
        .map(|i| QODER_CUSTOM_ALPHABET[i])
}

/// Encode plaintext bytes with Qoder's WAF-bypass scheme.
///
/// Port of `qoderEncodeBody` (`open-sse/shared/qoder/encoding.js:32`).
/// Infallible: every byte string produces a deterministic encoded
/// string (empty input → `""`).
pub fn qoder_encode_body(plaintext: &[u8]) -> String {
    let std = STANDARD.encode(plaintext);
    let n = std.len();
    let a = n / 3;
    // [tail][mid][head]
    let mut rearranged = String::with_capacity(n);
    rearranged.push_str(&std[n - a..]);
    rearranged.push_str(&std[a..n - a]);
    rearranged.push_str(&std[..a]);

    // Substitute via S2C; chars >= 128 pass through unchanged
    // (impossible for base64 output, kept for fidelity).
    let mut out = String::with_capacity(n);
    for ch in rearranged.chars() {
        let c = ch as u32;
        if c < 128 {
            let b = c as u8;
            match s2c(b) {
                Some(mapped) => out.push(mapped as char),
                None => out.push(ch),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
