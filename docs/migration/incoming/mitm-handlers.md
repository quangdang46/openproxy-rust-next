# mitm-handlers — src/mitm/handlers/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/mitm/handlers/` (CJS module; `fetchRouter`, `pipeSSE`, `pipeTransformedSSE`, `pipeTransformedEventStream` + per-tool handlers — all js_only) | behavioral-spec — mitm area | local | no (pending enable) | n/a — no crate (IO-bound unit) | BLOCKED |

Notes: 5 CJS files / ~781 LOC (`require`/`module.exports` — not ESM, so
not bridge-importable as written). `base.js` (225 LOC) exports the
shared plumbing: `fetchRouter` POSTs to `MITM_ROUTER_BASE`/`ROUTER_API_KEY`
(env, base.js:3-7) with header stripping (`STRIP_HEADERS` :10-13);
`pipeSSE`/`pipeTransformedSSE`/`pipeTransformedEventStream` pump a
fetch `Response` body through `http.ServerResponse` with SSE line
parsing and a `transformFn` callback (:43-224). `kiro.js` (580 LOC)
contains the Kiro EventStream translator — CRC32 table (:17-33),
`extractThinking` state machine (:56+), AWS event-stream frame build —
much of it pure byte/string logic, BUT it is invoked only inside the
streaming pipe callbacks and the module also does `fs.appendFileSync`
debug logging (:9-14) and `require("../config")` env reads. `antigravity.js`
(33), `copilot.js` (35), `cursor.js` (15) are thin per-tool wrappers
over the same pipes.

Distinct from crate `rust/mitm` which ports `src/mitm/` top-level files
(`antigravityIdeVersion.js`, `config.js`, `winElevated.js` — see
`mitm.md`, RUST_PASS). The MITM server/proxy itself
(`src/mitm/server.js`, `manager.js`, `cert/`, `dns/`) stays JS; these
handlers are stream-IO glue. Pure candidates if ever extracted:
`crc32`, the EventStream frame codec, `extractThinking` — recommend a
dedicated pure-helper unit rather than bridging this CJS IO module.
