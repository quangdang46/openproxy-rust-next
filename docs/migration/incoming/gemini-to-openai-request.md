# gemini-to-openai-request — open-sse/translator/request/gemini-to-openai.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/gemini-to-openai.js` (`geminiToOpenAIRequest`) | behavioral-spec/04-core-engine/gemini-to-openai-request | local | yes | diff 279/279; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is
`rust/gemini-to-openai-request/oracle.mjs` — a staged copy of the request
translator (register() pulls the whole registry; deps inlined:
`adjustMaxTokens`, `encodeDataUri`, `collapseTextParts`). Contract:
`geminiToOpenAIRequest(model, body, stream) -> result` — pure, no
state/mutation/entropy. `src/port.rs` is the real port; the JS module
delegates to `rust-runtime/` with `.gemini-to-openai.orig.js` fallback.
No `js_only` exports; `register()` stays JS. First request-side unit.
