# openai-to-cursor-request — open-sse/translator/request/openai-to-cursor.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/openai-to-cursor.js` (`openaiToCursorRequest`) | behavioral-spec/04-core-engine/openai-to-cursor | local | yes | diff 215/215; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is
`rust/openai-to-cursor-request/oracle.mjs` — a staged copy of the request
translator (register() pulls the whole registry; deps inlined). Contract:
`openaiToCursorRequest(model, body, stream, credentials) -> result` — pure,
no state/mutation/entropy (model/stream/credentials unused); two-pass
`convertMessages` over message metadata. `src/port.rs` is the real port;
the JS module delegates to `rust-runtime/` with `.openai-to-cursor.orig.js`
fallback. No `js_only` exports; `register()` stays JS.
