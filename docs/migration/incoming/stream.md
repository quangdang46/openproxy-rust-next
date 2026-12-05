# stream — open-sse/utils/stream.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/utils/stream.js` (all 3 exports js_only) | behavioral-spec (open-sse utils) | local | no (pending enable) | n/a | PARTIAL |

Notes: `createSSEStream`, `createSSETransformStreamWithLogger`,
`createPassthroughStreamWithLogger` all construct SSE `TransformStream`s /
`Response` objects with request-logger closures — streams and callbacks
cannot cross the JSON wire; correctly js_only. `port.rs` keeps stubs.
Crate `rust/stream`.
