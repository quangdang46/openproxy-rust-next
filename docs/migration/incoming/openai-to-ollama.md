# openai-to-ollama — open-sse/translator/request/openai-to-ollama.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/openai-to-ollama.js` (`openaiToOllamaRequest`) | behavioral-spec/04-core-engine/openai-to-ollama | local | yes | diff 209/209; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is `rust/openai-to-ollama/oracle.mjs` — a
staged copy of the request translator (register() pulls the whole
registry; deps inlined). Contract:
`openaiToOllamaRequest(model, body, stream) -> result` — pure, no
state/mutation/entropy; two-pass `normalizeMessages` (assistant tool_calls
-> toolCallMap, per-role conversion). `src/port.rs` is the real port; the
JS module delegates to `rust-runtime/` with `.openai-to-ollama.orig.js`
fallback. No `js_only` exports; `register()` stays JS.
