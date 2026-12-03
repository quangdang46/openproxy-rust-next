# api-pxpipe-install — src/app/api/pxpipe/install/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/pxpipe/install/` (`POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: `POST` calls `installPxpipe` (npm install, fs), `unloadPxpipe`,
`runHealthCheck` from `@/lib/pxpipe/*` then `NextResponse.json` — process/
fs/network, not bridgeable → `js_only`. `exports: []`; port.rs holds
`Err("js_only: POST stays in JS")`. Gate: all checks pass except
`recording`/`behavior` (expected). `enable` must NOT be run.
