# proxy-test — src/app/api/settings/proxy-test/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/settings/proxy-test/` (`POST` js_only) | n/a (Next.js route) | local | no (pending enable) | record impossible; gate fails only on `behavior` (no cases) | PARTIAL |

Notes: Single Next.js route handler — `POST` parses JSON body, awaits `testProxyUrl()` from `@/lib/network/proxyTest` (real network probe + timeout) and maps the result to `NextResponse` status codes. All IO-bound → `POST` is `js_only`. The actual probe logic lives in `src/lib/network/proxyTest` (separate unit — check plan/other agents for its coverage). `record` impossible: `next/server` unresolvable by plain Node (Next 16). Gate: all pass except `behavior`. Enable safe later.
