# claude-to-openai — open-sse/translator/request/claude-to-openai.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/claude-to-openai.js` (`claudeToOpenAIRequest`) | behavioral-spec/04-core-engine/claude-to-openai-request | local | yes | diff 316/316; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is `rust/claude-to-openai/oracle.mjs` — a
staged copy of the request translator (register() pulls the whole registry;
deps inlined). `src/port.rs` is the real port; the JS module delegates to
`rust-runtime/` with `.claude-to-openai.orig.js` kept as fallback. Contract:
`claudeToOpenAIRequest(model, body, stream, credentials, opts) -> result` —
pure, `credentials` unused by the unit, `opts={}` default. No `js_only`
exports; `register()` stays JS.
