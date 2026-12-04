# cursor-resp — open-sse/translator/response/cursor-to-openai.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/response/cursor-to-openai.js` (`cursorToOpenAIResponse`) | behavioral-spec/04-core-engine/cursor-to-openai | local | yes | diff 272/272; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is `rust/cursor-resp/oracle.mjs` — a
verbatim staged copy of `cursorToOpenAIResponse` (the register() side
effect pulls the whole translator registry). The function is a passthrough:
falsy chunk -> null, truthy -> identity; `state` param unused, as in
source. `src/port.rs` is the real port; the JS module delegates to
`rust-runtime/` with `.cursor-to-openai.orig.js` fallback. No `js_only`
exports; `register()` stays JS.
