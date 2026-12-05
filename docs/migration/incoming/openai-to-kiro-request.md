# openai-to-kiro-request — open-sse/translator/request/openai-to-kiro.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/openai-to-kiro.js` (`openaiToKiroRequest`) | behavioral-spec/04-core-engine/openai-to-kiro-request | local | yes | diff 202/202; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is
`rust/openai-to-kiro-request/oracle.mjs` — a staged copy of the request
translator (register() pulls the whole registry; inlined
kiroConstants subset). Contract:
`openaiToKiroRequest(model, body, stream, credentials, entropy) -> result`
with staged `entropy{now,uuid}` — pending-buffer message merge,
`profileArn` accountBoundAuth gate, `applyKiroSessionReplay` +
`canonicalizeKiroConversation`. `src/port.rs` is the real port; the JS
module delegates to `rust-runtime/openai-to-kiro-request.js` (imports
`revive.mjs` from the crate) with `.openai-to-kiro.orig.js` fallback.
No `js_only` exports; `register()` stays JS. Sibling crate
`rust/openai-to-kiro` is a dead duplicate scaffold — see its fragment.
