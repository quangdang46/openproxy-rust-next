//! Claude thinking-signature validation — `claudeSignature.js`.
//!
//! Real-Rust port of 9router `open-sse/utils/claudeSignature.js`
//! (`hasClaudeSignaturePrefix`, `isValidClaudeSignature`), migrated off
//! the rust-anything JS-semantics scaffold. Reference behavior: the JS
//! wrapper at `js/9router/open-sse/utils/claudeSignature.js`.
//!
//! Signature forms (ported from CLIProxyAPI `internal/signature`):
//! - **E-form** — single-layer base64; valid iff the decoded payload's
//!   first byte is the Claude marker `0x12`.
//! - **R-form** — double-layer base64; the outer payload must decode to
//!   a string starting with `E`, and the inner base64 decode must again
//!   start with `0x12`.
//! - A `"#"` cache prefix (`"...#sig"`) is stripped before validation.
//!
//! Base64 decoding is Node-`Buffer.from(s, "base64")` lenient: both
//! `+/` and `-_` alphabets, non-alphabet characters skipped, `=`
//! terminates decoding, missing padding tolerated.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (24 cases) through both functions.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`&str` input.** JS maps falsy inputs (`null`, `0`, `false`, `""`)
//!   to `""` and throws `TypeError` on truthy non-strings (the
//!   `(rawSignature || "").trim` call). The typed API takes `&str` —
//!   callers pass `""` for absent signatures; non-string inputs are
//!   unrepresentable.
//! - **UTF-16 length cap.** JS measures `sig.length` in UTF-16 code
//!   units; the typed API counts `encode_utf16()` units identically, so
//!   astral characters count as 2 — same semantics.
//! - **`#` search.** JS `indexOf('#')` is a UTF-16 code-unit index;
//!   `str::find('#')` locates the same ASCII character and slicing after
//!   it is equivalent for any well-formed `&str`.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` / `js/9router/open-sse/utils/claudeSignature.js`
//! keep working during the JS→Rust transition. The scaffold is slated for
//! deletion — see the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free and uses no JS-semantics helpers.
// The `napi-compat` transition module (src/napi.rs) retains the
// scaffold's `unsafe` buffer access, so the crate cannot carry
// `#![forbid(unsafe_code)]` until that feature is deleted.

/// Maximum accepted signature length, in UTF-16 code units (JS
/// `sig.length` semantics — astral characters count as 2).
pub const MAX_CLAUDE_SIGNATURE_LEN: usize = 32 * 1024 * 1024;

/// First decoded byte marking a genuine Claude signature payload.
pub const CLAUDE_SIGNATURE_MARKER: u8 = 0x12;

/// `(rawSignature || "").trim()` + `#`-cache-prefix strip, on plain
/// strings. Everything before and including the first `#` is discarded,
/// then the remainder is trimmed — matching the JS original.
fn strip_cache_prefix(sig: &str) -> &str {
    let sig = sig.trim();
    if sig.is_empty() {
        return "";
    }
    match sig.find('#') {
        Some(i) => sig[i + '#'.len_utf8()..].trim(),
        None => sig,
    }
}

/// One base64 digit value, accepting both the `+/` and `-_` alphabets
/// (Node `Buffer` leniency).
fn b64_val(c: char) -> Option<u32> {
    match c {
        'A'..='Z' => Some(c as u32 - 'A' as u32),
        'a'..='z' => Some(c as u32 - 'a' as u32 + 26),
        '0'..='9' => Some(c as u32 - '0' as u32 + 52),
        '+' | '-' => Some(62),
        '/' | '_' => Some(63),
        _ => None,
    }
}

/// Node `Buffer.from(s, "base64")` decode (lenient): non-alphabet chars
/// skipped, `=` terminates, unpadded tails still emit bytes.
fn node_b64_decode(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut nbits = 0u32;
    for c in s.chars() {
        if c == '=' {
            break;
        }
        let Some(v) = b64_val(c) else { continue };
        acc = (acc << 6) | v;
        nbits += 6;
        if nbits >= 8 {
            nbits -= 8;
            out.push(((acc >> nbits) & 0xFF) as u8);
            acc &= (1u32 << nbits) - 1;
        }
    }
    out
}

/// Whether the signature carries a Claude `E`/`R` form prefix.
///
/// Port of `hasClaudeSignaturePrefix`
/// (`open-sse/utils/claudeSignature.js:16`): after trimming and
/// stripping any `#` cache prefix, the signature must be non-empty and
/// start with `E` or `R`.
pub fn has_claude_signature_prefix(raw_signature: &str) -> bool {
    let sig = strip_cache_prefix(raw_signature);
    !sig.is_empty() && matches!(sig.chars().next(), Some('E' | 'R'))
}

/// Whether the signature fully validates as a Claude thinking signature.
///
/// Port of `isValidClaudeSignature`
/// (`open-sse/utils/claudeSignature.js:22`): empty or over-length
/// signatures are invalid; `E`-form requires the first decoded byte to
/// be [`CLAUDE_SIGNATURE_MARKER`]; `R`-form requires the outer decode to
/// start with `E` and the inner decode to start with the marker; any
/// other prefix is invalid.
pub fn is_valid_claude_signature(raw_signature: &str) -> bool {
    let sig = strip_cache_prefix(raw_signature);
    if sig.is_empty() || sig.encode_utf16().count() > MAX_CLAUDE_SIGNATURE_LEN {
        return false;
    }
    match sig.chars().next() {
        Some('E') => {
            let decoded = node_b64_decode(sig);
            !decoded.is_empty() && decoded[0] == CLAUDE_SIGNATURE_MARKER
        }
        Some('R') => {
            let outer = node_b64_decode(sig);
            if outer.is_empty() || outer[0] != b'E' {
                return false;
            }
            // Buffer.toString() = UTF-8 with U+FFFD replacement.
            let inner_str = String::from_utf8_lossy(&outer);
            let inner = node_b64_decode(&inner_str);
            !inner.is_empty() && inner[0] == CLAUDE_SIGNATURE_MARKER
        }
        _ => false,
    }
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
