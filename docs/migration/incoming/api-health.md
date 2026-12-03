# api-health — src/app/api/health/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/health/` (`GET`, `OPTIONS` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Both exports are Next.js route handlers — `GET` returns
`NextResponse.json({ok:true}, {headers: CORS})`, `OPTIONS` returns
`NextResponse(null, 204)`. Response objects are not bridgeable → all
`js_only` per ADR-0003 / auth-status convention. `exports: []`;
port.rs holds compiling `Err("js_only: …")` stubs. Every gate check
passes except `recording`/`behavior` (impossible with zero portable
exports). `enable` must NOT be run — nothing to switch on.
