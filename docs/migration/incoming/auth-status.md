# auth-status — src/app/api/auth/status/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/auth/status/` (`GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Sole export `GET` is a Next.js route handler — awaits `cookies()`,
`getSettings()`, `getDashboardAuthSession()` and returns `NextResponse.json`.
All IO/Response-bound → `js_only` per ADR-0003 (Response not JSON-bridgeable).
Crate scaffolded + builds clean; every other gate check passes (fmt, clippy,
unsafe, size, panics). `port::get` is an `Err` stub so generated bindings
compile; `enable` must rewire `GET` to the JS original. No portable logic
exists in this unit.
