//! OpenAI → Vertex request translation — real-Rust port of
//! `openaiToVertexRequest` (`open-sse/translator/request/openai-to-vertex.js`),
//! migrated off the rust-anything JS-semantics scaffold. Reference
//! behavior: the JS wrapper at
//! `js/9router/open-sse/translator/request/openai-to-vertex.js`.
//!
//! Semantics (mirroring the recorded JS original, OPENAI→VERTEX):
//! delegates to the `openai-to-gemini-request` port, then
//! `postProcessForVertex` — `thoughtSignature` →
//! `DEFAULT_THINKING_VERTEX_SIGNATURE`, `delete id` from
//! `functionCall`/`functionResponse` via `shift_remove` (JS `delete`
//! preserves key order; `Map::remove` is swap_remove), `contents`
//! iteration protocol incl. `$map`/`$set`/string. Staged `entropy` is
//! the gemini contract forwarded verbatim.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (273 cases, 27 recorded JS
//! throws) through the typed API; `tests/unit.rs` covers the domain
//! rules.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`Value` at the boundary** (plan §2.3): `model`/`body`/`stream`/
//!   `credentials`/`entropy` are arbitrary JSON in the original —
//!   request bodies have no single typed shape. The port is the
//!   JS-semantics engine and honors wire markers (`$undefined`,
//!   `$num`, `$utf16`, `$map`, `$set`, …) exactly; recorded cases
//!   containing markers replay with full fidelity where the marker
//!   reaches `port::` unchanged.
//! - **Errors are `String`s** carrying the JS error message (e.g.
//!   `"Cannot read properties of null (reading 'temperature')"`).
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` are pure Rust (`serde_json` + the
//! `openai-to-gemini-request` path dep) and graduated to the
//! implementation — the typed API delegates to `port::` directly.
//! `src/wire.rs` + `src/napi.rs` are the rust-anything N-API/binary-wire
//! transition glue, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` / the JS wrapper keep working during the
//! JS→Rust transition. They are slated for deletion — see the feature
//! comment in `Cargo.toml`.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `openaiToVertexRequest(model, body, stream, credentials, entropy)`
/// → the Vertex-shaped Gemini request body.
///
/// Port of `openaiToVertexRequest`
/// (`open-sse/translator/request/openai-to-vertex.js:37`). All five
/// arguments are arbitrary JSON in the original and stay `&Value`
/// here; `Err` carries the JS error message verbatim.
pub fn openai_to_vertex_request(
    model: &Value,
    body: &Value,
    stream: &Value,
    credentials: &Value,
    entropy: &Value,
) -> Result<Value, String> {
    port::openai_to_vertex_request(
        model.clone(),
        body.clone(),
        stream.clone(),
        credentials.clone(),
        entropy.clone(),
    )
}
