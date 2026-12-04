# kimchi-strip — open-sse/executors/kimchi.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/kimchi.js` (`stripReasoningContent` ported; `KimchiExecutor` class js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 20/20 | RUST_PASS |

Notes: `rust-anything.json` unit is the real file
`open-sse/executors/kimchi.js` (no staged oracle). One export ported:
`stripReasoningContent` (:79) — strips reasoning/thinking content from a
request body before upstream dispatch. js_only: `KimchiExecutor`
(:95-123, `export default`) — executor class with IO (extends
`DefaultExecutor`). The JS file does not yet delegate to `rust-runtime/`
— enable pending. `src/port.rs` has no `unimplemented!`; `kimchi_strip.node`
built.
