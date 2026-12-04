# gemini-to-openai — open-sse/translator/response/gemini-to-openai.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/response/gemini-to-openai.js` (`geminiToOpenAIResponse`) | behavioral-spec/04-core-engine/gemini-to-openai | local | yes | diff 210/210; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is `rust/gemini-to-openai/oracle.mjs` — a
staged copy of the response translator (register() pulls the whole
registry; deps inlined: `toOpenAIUsage`, `toOpenAIFinish`, reasoning
helpers). Contract:
`geminiToOpenAIResponse(chunk, state, entropy) -> { response, state, effects }`.
`src/port.rs` is the real port; the JS module delegates to `rust-runtime/`
with `.gemini-to-openai.orig.js` fallback. No `js_only` exports;
`register()` stays JS.
