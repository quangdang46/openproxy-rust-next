# openai-to-vertex — open-sse/translator/request/openai-to-vertex.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/openai-to-vertex.js` (`openaiToVertexRequest`) | behavioral-spec/04-core-engine/openai-to-vertex-request | local | yes | diff 273/273; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is `rust/openai-to-vertex/oracle.mjs` — a
staged copy of the request translator for OPENAI->VERTEX (register() pulls
the whole registry; deps inlined). Contract:
`openaiToVertexRequest(model, body, stream, credentials, entropy) ->
result` — delegates to the `openai-to-gemini-request` port then
`postProcessForVertex` (thoughtSignature -> DEFAULT_THINKING_VERTEX_SIGNATURE,
`delete id` via shift_remove to preserve JS key order). `src/port.rs` is
the real port; the JS module delegates to `rust-runtime/` with
`.openai-to-vertex.orig.js` fallback. No `js_only` exports; `register()`
stays JS. NOTE: binary wire path disabled — dep chain wins the
`rustAnythingWireInit` napi slot.
