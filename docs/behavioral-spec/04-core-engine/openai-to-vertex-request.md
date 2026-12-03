# openai-to-vertex-request — OpenAI → Vertex request

Unit: `js/9router/open-sse/translator/request/openai-to-vertex.js`
(original preserved as `.openai-to-vertex.orig.js`).
Port: `rust/openai-to-vertex` (crate `openai-to-vertex`).

Registers `OPENAI → VERTEX`: `openaiToVertexRequest(model, body, stream,
credentials=null)`.

## Contract

`openaiToVertexRequest` is a thin wrapper:

1. `gemini = openaiToGeminiRequest(model, body, stream, credentials)` —
   delegates to the (ported) OpenAI→Gemini translator.
2. `postProcessForVertex(gemini)` mutates the Gemini body in place:
   - for every `turn` of `body.contents` (iteration-protocol loop; throws
     `X is not iterable` on non-iterable contents), if `Array.isArray(turn.parts)`
     fails the turn is skipped (`continue`);
   - for every `part` of `turn.parts`:
     - `part.thoughtSignature !== undefined` → overwritten with
       `DEFAULT_THINKING_VERTEX_SIGNATURE`
       (`open-sse/config/defaultThinkingSignature.js`);
     - `part.functionCall && "id" in part.functionCall` → `delete ...id`;
     - `part.functionResponse && "id" in part.functionResponse` → `delete ...id`.

Reads throw V8-faithful errors (`Cannot read properties of null/undefined
(reading 'parts'|'thoughtSignature'|'functionCall'|'functionResponse')`);
`in` on a primitive RHS throws `Cannot use 'in' operator to search for 'id'
in X`.

## Rust port notes

- `port::openai_to_vertex_request` calls
  `openai_to_gemini_request::port::openai_to_gemini_request` (path dep) then
  applies `post_process_for_vertex` on the returned `Value` — mutations reach
  the result because the gemini port returns an owned tree.
- Iteration protocol over `contents` is replicated: arrays/sets in place,
  strings yield per-code-point temporaries, `$map` marker yields cloned
  `[k,v]` pairs, `$set` yields in-place items, anything else →
  `body.contents is not iterable`.
- JS `delete` preserves key order → `Map::shift_remove` (NOT `remove`,
  which is `swap_remove` under `preserve_order` and reorders keys — this
  was a real diff failure, fixed).
- Wire-marker-aware truthiness (`$undefined`/`$num`/`$utf16`/`$bigint`)
  for `part.functionCall &&` and `body?.contents` guards.

## Entropy / adapter

Production signature has no entropy; the port takes the gemini contract
`entropy = { now, uuids[], rands[], thoughtSigs{}, maxOutput }` forwarded
verbatim to the gemini port. The JS adapter (`openai-to-vertex.js`) mirrors
`openai-to-gemini.js`'s `rustEntropy(model)` (Date.now, empty uuids → real
v4 fallback, 8 Math.random rands, `snapshotGeminiThoughtSignatures(model)`,
claude-only `maxOutput`) and `wireSafe` gating with `.orig.js` fallback +
`revive()`.

## Binary wire

Disabled in `index.cjs`: the dep chain
(`openai-to-gemini-request → openai-to-claude-request → max-tokens` scaffold)
wins the shared `rustAnythingWireInit` napi slot, so this crate's wire
buffers never register (same precedent as `openai-to-gemini-request`). All
calls use the JSON path — same port fns.

## Verification

- `rust-anything diff`: **273/273** recorded cases match (27 throws)
- `parity-manual.mjs`: **57/57**
- `fuzz-parity.mjs`: **20000/20000**
- `rust-anything gate`: **ALL pass** (fmt, clippy, cargo test, unsafe,
  lockfile, ported, size 0.0x, error cases, panics, build, api, behavior)
- Consumer vitest: vertex-location + gemini request suites **58/58**;
  golden-request + format-roundtrip **12/12**
