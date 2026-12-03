# auth-status — src/app/api/auth/status/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/auth/status/` (0 ported; `GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff n/a (0 cases), gate fail (behavior only — no recorded cases possible) | PARTIAL |

Notes: Sole export `GET` is a Next.js route handler — awaits `cookies()`,
`getSettings()`, `getDashboardAuthSession()` and returns `NextResponse.json`.
All IO/Response-bound → `js_only` per ADR-0003 (Response not JSON-bridgeable;
`next/server` also unresolvable under plain Node, so record cannot import it).
`exports: []`; port.rs holds a compiling `Err("js_only: …")` stub so bindings
build. Every gate check passes except `behavior` (impossible with zero portable
exports — same as api-health/vercel-deploy precedents). No portable logic exists
in this unit; `enable` must NOT be run — there is nothing to switch on.
Consumer test: `tests/unit/auth-status.test.js` — passes; JS source untouched.
