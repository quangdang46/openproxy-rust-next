# responses-compact — src/app/api/v1/responses/compact/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/responses/compact/` (`OPTIONS`,`POST` (js_only) ported) | behavioral-spec/04-core-engine | local | no (pending enable) | diff n/a (0 cases), gate fail | PARTIAL |

Notes: OPTIONS returns a bare Response (records as {}, unverifiable per ADR-0003); POST injects body._compact and delegates to handleChat — pipeline IO. exports:[], OPTIONS+POST js_only; gate fails only on empty recording. Do NOT enable.
