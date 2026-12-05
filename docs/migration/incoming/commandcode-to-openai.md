# commandcode-to-openai — open-sse/translator/response/commandcode-to-openai.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/response/commandcode-to-openai.js` (`commandCodeToOpenAIResponse`) | behavioral-spec/04-core-engine/commandcode-to-openai | local | yes | diff 210/210; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is
`rust/commandcode-to-openai/oracle.mjs` — a staged copy of the response
translator for the commandcode NDJSON/AI-SDK event stream (register() pulls
the whole registry; deps inlined). Contract:
`commandCodeToOpenAIResponse(chunk, state, entropy) -> { response, state }`.
`src/port.rs` is the real port; the JS module delegates to `rust-runtime/`
with `.commandcode-to-openai.orig.js` fallback. No `js_only` exports;
`register()` stays JS.
