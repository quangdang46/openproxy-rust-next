# oauth-iflow-cookie — src/app/api/oauth/iflow/cookie/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/iflow/cookie/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 137-LOC route (`src/app/api/oauth/iflow/cookie/route.js`). Sole
export `POST` (route.js:9) implements iFlow cookie auth: validates the
cookie contains `BXAuth=` and appends a trailing `;`
(route.js:18-26), GETs `https://platform.iflow.cn/api/openapi/apikey`
for key metadata (route.js:29-52), POSTs `{name}` to refresh the API
key (route.js:66-90), extracts only `BXAuth` back out of the cookie
via regex (route.js:104-106), then `createProviderConnection`
(`@/models`, route.js:109-121) with `authType:"cookie"`, masked key in
the response (route.js:129). Two live `fetch` calls + DB write —
js_only. Cookie-normalize/BXAuth-extract snippets are inline, not
exported.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: keep JS.
