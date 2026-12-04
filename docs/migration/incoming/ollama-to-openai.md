# ollama-to-openai — open-sse/translator/response/ollama-to-openai.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/response/ollama-to-openai.js` (`ollamaToOpenAIResponse`, `ollamaBodyToOpenAI`) | behavioral-spec/04-core-engine/ollama-to-openai | local | yes | diff 299/299; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is `rust/ollama-to-openai/oracle.mjs` — a
staged copy of the response translator (register() pulls the whole
registry; deps inlined). Two exports: the streaming
`ollamaToOpenAIResponse(chunk, state, entropy) -> { response, state }`
(in-place `state` mutation is written back in `index.cjs` — see
`fix-ollama-to-openai.md`) and `ollamaBodyToOpenAI` for non-stream bodies.
`src/port.rs` is the real port; the JS module delegates to `rust-runtime/`
with `.ollama-to-openai.orig.js` fallback. No `js_only` exports;
`register()` stays JS. CAVEAT (from chat-core fragment): this crate's napi
bridge is NOT feature-gated — it must not be added as a path dep of another
cdylib (collides on `rustAnythingWireInit`); `chat-core` inlined the needed
subset instead.
