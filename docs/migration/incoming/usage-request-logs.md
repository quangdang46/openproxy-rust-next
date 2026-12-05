# usage-request-logs — src/app/api/usage/request-logs/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/request-logs/` (0 ported; `GET` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 0 cases (all exports js_only); diff n/a; gate fail — behavior only | PARTIAL |

Notes: 13-LOC route (`route.js`). Sole export `GET` (:4) is a
byte-for-byte behavioral duplicate of `usage/logs` (:4-12): calls
`getRecentLogs(200)` (`@/lib/usageDb` :2), `NextResponse.json`, same
500 shape (only the `console.error` tag differs, :9-10). DB-read
passthrough → js_only; zero portable surface. Scaffold `rust/usage-request-logs` exists (bridged later); port.rs holds a compiling `Err("js_only: …")` stub; gate passes all checks except `behavior` (0 cases — nothing portable). Do NOT enable. Keep JS; consider deprecating one of
the two identical routes upstream.
