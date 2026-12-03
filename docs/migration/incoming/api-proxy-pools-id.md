# api-proxy-pools-id — src/app/api/proxy-pools/[id]/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/proxy-pools/[id]/` (`GET`, `PUT`, `DELETE`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-12. 101-LOC route
(`src/app/api/proxy-pools/[id]/route.js`). All three exports are
Next.js route handlers doing DB IO via `@/models`
(`getProxyPoolById`, `updateProxyPool`, `deleteProxyPool`,
`getProviderConnections` — route.js:53-99), `request.json()` parsing,
and `NextResponse.json` — js_only; nothing pure is exported.

Module-private helpers `normalizeProxyPoolUpdate` (route.js:8 —
field validation/defaults for name/proxyUrl/noProxy/isActive/
strictProxy/type) and `countBoundConnections` (route.js:43) are not
exported. The type-whitelist `["http","vercel","cloudflare","deno",
"netlify"]` and the 409 "in use" guard are the only notable logic;
both live inside the handlers.

Evidence: `rust-anything record` fails at module load —
`ERR_MODULE_NOT_FOUND: js/9router/node_modules/next/server`. Scaffold
crate removed; no coverage faked. Orchestrator: proxy-pool CRUD is
dashboard glue over `@/models`; keep JS.
