# kiro-to-openai — open-sse/translator/response/kiro-to-openai.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/response/kiro-to-openai.js` (`kiroToOpenAIResponse`) | behavioral-spec/04-core-engine/kiro-to-openai | local | yes | diff 303/303; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is `rust/kiro-to-openai/oracle.mjs` — a
staged copy of the response translator for the Kiro event-stream format
(register() pulls the whole registry; deps inlined). Contract:
`kiroToOpenAIResponse(chunk, state, entropy) -> { response, state }` — SSE
`event:`/`data:` line parser with `:event-type:`/`:content-type:` variants.
`src/port.rs` is the real port; the JS module delegates to `rust-runtime/`
with `.kiro-to-openai.orig.js` fallback. No `js_only` exports;
`register()` stays JS.
