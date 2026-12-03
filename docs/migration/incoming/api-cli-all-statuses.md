# api-cli-all-statuses — src/app/api/cli-tools/all-statuses/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/all-statuses/` (`GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: `GET` is a batch endpoint: `Promise.all` over a `STATUS_GETTERS`
map of 21 cli-tools/*-settings route `GET` handlers, `res.json()` each,
`Object.fromEntries`, `NextResponse.json` — pure orchestration over other
route handlers + Response objects, not bridgeable → `js_only`. `exports:
[]`; port.rs holds `Err("js_only: GET stays in JS")`. Gate: all checks
pass except `recording`/`behavior` (expected). `enable` must NOT be run.
