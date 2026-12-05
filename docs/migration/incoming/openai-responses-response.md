# openai-responses-response — open-sse/translator/response/openai-responses.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/response/openai-responses.js` (`openaiToOpenAIResponsesResponse`, `openaiResponsesToOpenAIResponse`) | behavioral-spec/04-core-engine/openai-responses-response | local | yes | diff 481/481; full evidence in module-status.md row | RUST_PASS |

Notes: `rust-anything.json` unit is
`rust/openai-responses-response/oracle.mjs` — a staged copy of the response
translator for the OpenAI Responses API (register() pulls the whole
registry; the JS-semantics toolkit was copied from this crate into
`chat-core`). Contracts:
`openaiToOpenAIResponsesResponse(chunk, state) -> { response, state }` and
`openaiResponsesToOpenAIResponse(chunk, state, entropy) -> { response, state }`
— usage capture before the choices guard, `resp_<id>`/`msg_<respId>_<idx>`
item ids, tool-call announce waits for both id and name, custom_tool_call
arg buffering, Map/Set state via `$map`/`$set` markers. `src/port.rs` is the
real port; the JS module delegates to `rust-runtime/` with
`.openai-responses.orig.js` fallback. No `js_only` exports; `register()`
stays JS.
