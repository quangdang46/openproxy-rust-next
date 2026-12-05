# openai-responses-request — open-sse/translator/request/openai-responses.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/openai-responses.js` (`openaiResponsesToOpenAIRequest`, `openaiToOpenAIResponsesRequest`) | behavioral-spec/04-core-engine/openai-responses-request | local | yes | diff 493/493; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is
`rust/openai-responses-request/oracle.mjs` — a staged copy of the request
translator for the OpenAI Responses API pivot (register() pulls the whole
registry; deps inlined). Contract:
`<fn>(model, body, stream, credentials, entropy) -> result` for both
directions — Responses→Chat item grouping and Chat→Responses rebuild. The
4 responsesApi helpers route through `wireSafe` into the `responsesapi-rs`
port fns with injected `now`, else ported `.orig` fallbacks. `src/port.rs`
is the real port; the JS module delegates to `rust-runtime/` with
`.openai-responses.orig.js` fallback. No `js_only` exports; `register()`
stays JS.
