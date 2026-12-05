# openai-to-antigravity — open-sse/translator/response/openai-to-antigravity.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/response/openai-to-antigravity.js` (`openaiToAntigravityResponse`) | behavioral-spec/04-core-engine/openai-to-antigravity | local | yes | diff 212/212; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is `rust/openai-to-antigravity/oracle.mjs`
— a staged copy of the response translator (register() pulls the whole
registry; deps inlined). Contract:
`(chunk, state, entropy) -> { response, state }` — tool_call accumulation
across chunks, toolNameMap state; `entropy.now` replaces `Date.now()`;
state mutations are returned, not relied on. `src/port.rs` is the real
port; the JS module delegates to `rust-runtime/` with
`.openai-to-antigravity.orig.js` fallback. No `js_only` exports;
`register()` stays JS.
