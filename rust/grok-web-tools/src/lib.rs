//! Typed Rust API for the pure string-surface exports of
//! `js/9router/open-sse/executors/grok-web-tools.js`
//! (`open-sse/executors/grok-web-tools.js` → `rust/grok-web-tools/index.cjs`).
//!
//! Converted exports (default build — no NAPI, no JS semantics):
//!
//! - [`has_open_tool_call_markup`] — `/<tool(?:_call)?$|<tool_call[^>]*$/`
//!   or an unclosed `<tool_call>` tag ⇒ true.
//! - [`strip_client_tool_manifest`] — removes the first injected
//!   `CLIENT_TOOLS: …` block (up to the next blank line or end of text)
//!   and trims.
//!
//! Deliberately NOT converted (documented remainder — they stay behind
//! the `napi-compat` feature / JS side):
//!
//! - `buildToolRegistry`, `buildClientToolManifest`, `buildGrokMessage`,
//!   `mapNativeToolCard`, `parseClientToolCallMarkup` — all take and
//!   return arbitrary JSON registry/message shapes (`toolsByName`,
//!   `executedToolKeys`, …) and `parseClientToolCallMarkup` /
//!   `mapNativeToolCard` fall back to `crypto.randomUUID()` (the
//!   nondeterministic `$randcall` path). A typed registry schema is a
//!   separate design task; until then these remain JS-semantics port
//!   functions under `napi-compat`.
//!
//! Divergences vs the JS originals (all in the direction of *stricter*
//! typing, never silently different results for valid inputs):
//!
//! - Inputs are `&str`, not arbitrary JS values. The JS versions apply
//!   `ToString`/truthiness coercion; callers must stringify first. The
//!   JS TypeError paths (e.g. `text.includes is not a function` on
//!   `null`) have no typed analogue — passing a string can never hit
//!   them.
//! - JS operates on UTF-16 code units; `&str` is UTF-8 scalar values.
//!   The markup needles and patterns are pure ASCII, so results are
//!   identical for every input — except that lone surrogates (only
//!   expressible in JS strings, never in Rust `&str`) cannot occur.
//! - [`strip_client_tool_manifest`] trims with the exact JS `trim`
//!   whitespace set (including U+FEFF, excluding U+0085 NEL which
//!   Rust's `char::is_whitespace` would wrongly strip).

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
pub mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;

use std::sync::LazyLock;

/// `/<tool(?:_call)?$|<tool_call[^>]*$/` — matches a trailing partial
/// `<tool`/`<tool_call` opener or an unterminated `<tool_call …` tag.
/// Pure-ASCII pattern: UTF-16-unit and UTF-8-scalar matching agree.
static RE_OPEN_MARKUP: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"<tool(?:_call)?$|<tool_call[^>]*$").unwrap());

/// JS `hasOpenToolCallMarkup(text)` → bool.
///
/// True while a `<tool_call>` block may still be streaming in: either the
/// regex above hits, or the text contains `<tool_call>` without a closing
/// `</tool_call>`.
pub fn has_open_tool_call_markup(text: &str) -> bool {
    if RE_OPEN_MARKUP.is_match(text) {
        return true;
    }
    text.contains("<tool_call>") && !text.contains("</tool_call>")
}

/// Exact JS `String.prototype.trim` whitespace set (ECMAScript
/// WhiteSpace + LineTerminator): tab..CR, space, NBSP, Ogham, en/em quad
/// … U+200A, line/paragraph separators, narrow NBSP, medium math space,
/// ideographic space, and BOM/ZWNBSP (U+FEFF). Deliberately excludes
/// U+0085 NEL, which Rust's `char::is_whitespace` would strip.
fn is_js_ws(c: char) -> bool {
    matches!(
        c as u32,
        0x0009..=0x000D
            | 0x0020
            | 0x00A0
            | 0x1680
            | 0x2000..=0x200A
            | 0x2028
            | 0x2029
            | 0x202F
            | 0x205F
            | 0x3000
            | 0xFEFF
    )
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_ws)
}

/// JS `stripClientToolManifest(text)` → string.
///
/// Removes the first `CLIENT_TOOLS: ` block injected by the JS-side
/// `buildClientToolManifest`: everything from the marker up to (but
/// not including) the next blank line `\n\n` — or end of text when no
/// blank line follows — is cut, then the result is `trim()`ed. Text
/// without the marker is returned trimmed.
///
/// JS truthiness: `""` is falsy and short-circuits to an empty result;
/// every non-empty `&str` is truthy, so `&str` needs no special case.
pub fn strip_client_tool_manifest(text: &str) -> String {
    const PREFIX: &str = "CLIENT_TOOLS: ";
    if let Some(start) = text.find(PREFIX) {
        let content_start = start + PREFIX.len();
        // Lazy `([\s\S]*?)(?=\n\n|$)`: cut at the first `\n\n` at/after
        // content_start, else at end of text.
        let cut = text[content_start..]
            .find("\n\n")
            .map(|i| content_start + i)
            .unwrap_or(text.len());
        let mut out = String::with_capacity(text.len());
        out.push_str(&text[..start]);
        out.push_str(&text[cut..]);
        js_trim(&out).to_string()
    } else {
        js_trim(text).to_string()
    }
}
