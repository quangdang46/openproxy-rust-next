# executors-windsurf — open-sse/executors/windsurf.js (partial exports)
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/windsurf.js` (`resolveWsModelId`, `grpcWebFrame`, `decodeCompletionChunk`) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 36/36, gate pass | RUST_PASS |

Notes: 36 cases, all match first-pass after port.rs (~770 lines with the
shared JS-semantics helper block: marker/Kind classifier, ToNumber/
ToString/to_length/to_index, array join, date helpers — same conventions
as executors-perplexity_web). Ported: `resolveWsModelId` (MODEL_ALIAS_MAP
lookup, windsurf.js:26-121), `grpcWebFrame` (1 flag byte + BE32 length +
payload; RangeError "Offset is outside the bounds of the DataView" /
TypeError "Cannot read properties of null (reading 'length')" edges),
`decodeCompletionChunk` (`{kind:"unknown"}` fallback for non-bytes input).
js_only: `buildGetChatMessageRequest`, `WindsurfExecutor`. `enable`-safe
for the three exports.
