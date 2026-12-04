# openai-to-claude-response — open-sse/translator/response/openai-to-claude.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/response/openai-to-claude.js` (`openaiToClaudeResponse`) | behavioral-spec/04-core-engine/openai-to-claude-response | local | yes | diff 333/333; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is
`rust/openai-to-claude-response/oracle.mjs` — a staged copy of the response
translator (register() pulls the whole registry; deps inlined). Contract:
`openaiToClaudeResponse(chunk, state, entropy) -> { response, state }`
returning ARRAY-or-null — usage capture (typeof-number coercion,
prompt=input+cacheRead+cacheCreate), `message_start` id fallback chain,
tool_use blocks. `src/port.rs` is the real port; the JS module delegates to
`rust-runtime/` with `.openai-to-claude.orig.js` fallback. No `js_only`
exports; `register()` stays JS.
