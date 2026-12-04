# open-sse-transformer — open-sse/transformer/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/transformer/` (2 files, 3 exports — all IO/stream-bound) | n/a | local | no (n/a — never enabled) | n/a — no crate | BLOCKED |

Notes: Assessment only; no crate created (both files are stream/IO bound,
`rust-anything bridge` not attempted per unit-level triage).

- `responsesTransformer.js` (export `createResponsesLogger`,
  `createResponsesApiTransformStream`): `fs.mkdirSync`/`writeFileSync`
  debug logging (lines 13-41), `process.cwd()`, returns a
  `TransformStream` — fs/env/stream IO, stays JS.
- `streamToJsonConverter.js` (export `convertResponsesStreamToJson`,
  line 49): consumes a `ReadableStream` of SSE chunks and aggregates —
  stream IO, stays JS.

Orchestrator: nothing portable; treat unit as permanently JS unless the
transform streams are re-expressed behind a pure function API.
