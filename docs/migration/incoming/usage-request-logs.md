# usage-request-logs — src/app/api/usage/request-logs/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/request-logs/` (`GET` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 13-LOC route (`route.js`). Sole export `GET` (:4) is a
byte-for-byte behavioral duplicate of `usage/logs` (:4-12): calls
`getRecentLogs(200)` (`@/lib/usageDb` :2), `NextResponse.json`, same
500 shape (only the `console.error` tag differs, :9-10). DB-read
passthrough → js_only; zero portable surface. No scaffold crate exists
for this unit — nothing to port. Keep JS; consider deprecating one of
the two identical routes upstream.
