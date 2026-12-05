# antigravity-to-openai-request — open-sse/translator/request/antigravity-to-openai.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/antigravity-to-openai.js` (`antigravityToOpenAIRequest`) | behavioral-spec/04-core-engine/antigravity-to-openai | local | yes | diff 211/211; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is `rust/antigravity-to-openai-request/oracle.mjs`
— a staged, self-contained copy of the request translator (the `register()`
side effect pulls the whole translator registry, so record/diff run against
the staged copy with deps inlined: `adjustMaxTokens`, `encodeDataUri`,
`collapseTextParts`, `budgetToEffort`, schema constants). `src/port.rs` is
the real port; the JS module delegates to `rust-runtime/` with the original
kept as `.antigravity-to-openai.orig.js`. Contract:
`antigravityToOpenAIRequest(model, body, stream) -> result` — pure, no
state/mutation/entropy. No `js_only` exports; `register()` itself stays JS.
