# dashboard-guard — src/dashboardGuard.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/dashboardGuard.js` (`isLocalRequest`, `proxy`, `isAuthenticated` — 0 ported, 3 js_only) | n/a (Next.js middleware) | local | no (pending enable) | record 0 cases, diff n/a, gate fail (recording+behavior only) | js_only |

Notes: All 3 bridgeable exports take a Next.js `NextRequest` — behavior
depends on `request.headers.get`/`cookies.get`/`nextUrl`, methods that
cannot cross the JSON wire (every JSON-representable input throws
TypeError before any logic runs). `proxy`/`isAuthenticated` additionally
hit settings DB, JWT verify and `NextResponse`; `isLocalRequest` reads
`process.env` (`NINEROUTER_PEER_TOKEN`, `NODE_ENV`). Pure helpers
(`isLoopbackHostname`, `isPublicLlmApi`, `extractApiKey`, path tables) are
module-private — no bridge surface. `export const __test__` is an object,
not bridgeable. Do NOT `enable`.
