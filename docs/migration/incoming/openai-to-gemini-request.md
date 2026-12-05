# openai-to-gemini-request — open-sse/translator/request/openai-to-gemini.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/openai-to-gemini.js` (`openaiToGeminiRequest`, `openaiToGeminiCLIRequest`, `openaiToAntigravityRequest`) | behavioral-spec/04-core-engine/openai-to-gemini-request | local | yes | diff 104/104; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is
`rust/openai-to-gemini-request/oracle.mjs` — a staged copy of the request
translator registering OPENAI->GEMINI/GEMINI_CLI/ANTIGRAVITY (register()
pulls the whole registry; deps inlined). Three exports share
`openaiToGeminiBase`; staged `entropy{now,uuids,rands,thoughtSigs,maxOutput}`
is synthesized by the adapter (`thoughtSigs` =
`snapshotGeminiThoughtSignatures(model)`). `src/port.rs` is the real port;
the JS module delegates to `rust-runtime/` with `.openai-to-gemini.orig.js`
fallback. No `js_only` exports; `register()` stays JS. NOTE: binary wire
path disabled — dep chain wins the `rustAnythingWireInit` napi slot via
`openai-to-claude-request`.
