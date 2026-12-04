# openai-to-commandcode — open-sse/translator/request/openai-to-commandcode.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/openai-to-commandcode.js` (`openaiToCommandCodeRequest`) | behavioral-spec/04-core-engine/openai-to-commandcode | local | yes | diff 302/302; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is
`rust/openai-to-commandcode/oracle.mjs` — a staged copy of the request
translator (register() pulls the whole registry; deps inlined). Contract:
`openaiToCommandCodeRequest(model, body, stream, credentials, entropy) ->
result` — staged `entropy{now,uuid,cwd,platform}`; two-pass
`convertMessages`, `toCommandCodeSessionUuid` sha256->UUID, config.date
from `new Date(now)`. `src/port.rs` is the real port; the JS module
delegates to `rust-runtime/` with `.openai-to-commandcode.orig.js`
fallback. No `js_only` exports; `register()` stays JS.
