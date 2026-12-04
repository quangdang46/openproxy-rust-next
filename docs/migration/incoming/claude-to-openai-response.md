# claude-to-openai-response — open-sse/translator/response/claude-to-openai.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/response/claude-to-openai.js` (`claudeToOpenAIResponse`) | behavioral-spec/04-core-engine/claude-to-openai-response | local | yes | diff 327/327; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is
`rust/claude-to-openai-response/oracle.mjs` — a staged copy of the response
translator (register() pulls the whole registry; deps inlined). Contract:
`claudeToOpenAIResponse(chunk, state, entropy) -> { response, state }`,
returning ARRAY-or-null. `src/port.rs` is the real port; the JS module
delegates to `rust-runtime/` with `.claude-to-openai.orig.js` fallback.
No `js_only` exports; `register()` stays JS.
