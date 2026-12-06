//! Gemini → OpenAI request translation — real-Rust port of
//! `geminiToOpenAIRequest` (`open-sse/translator/request/gemini-to-openai.js`),
//! migrated off the rust-anything JS-semantics scaffold. Reference
//! behavior: the JS wrapper at
//! `js/9router/open-sse/translator/request/gemini-to-openai.js` and its
//! oracle `js/9router/open-sse/translator/request/.gemini-to-openai.orig.js`;
//! contract in `docs/behavioral-spec/04-core-engine/gemini-to-openai-request.md`.
//!
//! Semantics (mirroring the recorded JS original): the function is
//! pure — a fresh `{model, messages, stream, ...}` object, no mutation
//! of `body`, no entropy. `generationConfig.maxOutputTokens` goes
//! through the inlined `adjustMaxTokens` rule (default/ceiling 64000,
//! 32000 minimum with non-empty tools), `temperature`/`topP` pass
//! through on a strict `!== undefined` check, `systemInstruction` text
//! is pushed first as a `system` message, `contents` parts convert to
//! OpenAI messages (`functionCall` → `tool_calls`, `functionResponse`
//! results collected ahead of any co-located message), and
//! `tools[].functionDeclarations` become OpenAI `function` tools. The
//! `tool.functionDeclarations` iteration is the file's only unguarded
//! iterable — non-iterable values throw the V8 source-text TypeError,
//! which `Err` carries verbatim.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (279 cases, 27 recorded JS
//! throws) through the typed API; `tests/unit.rs` covers the domain
//! rules. Final test execution is owner-run.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`Value` at the boundary** (plan §2.3): `model`/`body`/`stream`
//!   are arbitrary JSON in the original and stay `&Value` here — the
//!   request body has no single typed shape, and the JS original
//!   applies full JS coercion (`?.`, truthiness, `String()`,
//!   `Number()`, `JSON.stringify`) throughout. The port honors wire
//!   markers (`$undefined`, `$num`, `$utf16`, `$map`, `$set`, …)
//!   exactly like plain JSON, so recorded marker cases replay with
//!   full fidelity where the marker reaches the port unchanged.
//! - **Errors are `String`s** carrying the JS error message verbatim
//!   (e.g. `"TypeError: Cannot read properties of null (reading
//!   'generationConfig')"`); the recorded corpus stores the bare
//!   `Error.message`, which `tests/recorded.rs` strips before
//!   comparing.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust (`serde_json` only) and
//! graduated to the implementation — the typed API delegates to
//! `port::` directly. `src/wire.rs` + `src/napi.rs` are the
//! rust-anything N-API/binary-wire transition glue, compiled only
//! under the non-default `napi-compat` feature so `index.cjs` / the JS
//! wrapper keep working during the JS→Rust transition. They are
//! slated for deletion — see the feature comment in `Cargo.toml`.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `geminiToOpenAIRequest(model, body, stream)` → the OpenAI-shaped
/// request body `{model, messages, stream, ...}`.
///
/// Port of `geminiToOpenAIRequest`
/// (`open-sse/translator/request/gemini-to-openai.js`); registers for
/// both the GEMINI and GEMINI_CLI formats with the same function. All
/// three arguments are arbitrary JSON in the original and stay
/// `&Value` here; `Err` carries the JS error message verbatim.
pub fn gemini_to_open_ai_request(
    model: &Value,
    body: &Value,
    stream: &Value,
) -> Result<Value, String> {
    port::gemini_to_open_ai_request(model.clone(), body.clone(), stream.clone())
}
