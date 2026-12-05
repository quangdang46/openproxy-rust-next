# openai-to-claude-request — open-sse/translator/request/openai-to-claude.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/openai-to-claude.js` (`openaiToClaudeRequest`, `openaiToClaudeRequestForAntigravity`) | behavioral-spec/04-core-engine/openai-to-claude-request | local | yes | diff 515/515; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is
`rust/openai-to-claude-request/oracle.mjs` — a staged copy of the request
translator (register() pulls the whole registry; `env.maxOutput` injected =
`getCapabilitiesForModel(null, model).maxOutput` because the capabilities
crate is unreachable through the shared `rustAnythingWireInit` napi slot).
Two exports: `openaiToClaudeRequest` and
`openaiToClaudeRequestForAntigravity` (inner + Claude-Code system-block
drop). `src/port.rs` is the real port; the JS module delegates to
`rust-runtime/` with `.openai-to-claude.orig.js` fallback. `adjustMaxTokens`
routes through `wireSafe` to the `max-tokens` crate port (napi-compat) else
inlined orig. No `js_only` exports; `register()` stays JS. NOTE: this
crate's dep chain wins the `rustAnythingWireInit` napi slot — dependent
crates (openai-to-gemini-request, openai-to-vertex) must keep their binary
wire path disabled.
