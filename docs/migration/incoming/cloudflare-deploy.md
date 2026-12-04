# cloudflare-deploy — src/app/api/proxy-pools/cloudflare-deploy/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/proxy-pools/cloudflare-deploy/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 145-LOC route
(`src/app/api/proxy-pools/cloudflare-deploy/route.js`).
Sole export `POST` (route.js:50) deploys a Cloudflare Workers relay:
requires `{accountId, apiToken}` (route.js:53-59), defaults
`projectName` to `relay-${Date.now().toString(36)}` (route.js:55),
uploads the embedded `RELAY_WORKER_CODE` template (route.js:5-47) as
multipart `index.js` + `metadata.json` (compat date 2024-03-20,
observability on) via PUT to the Cloudflare v4 scripts API
(route.js:62-88), enables the workers.dev subdomain (route.js:91-104,
failure tolerated), resolves the account subdomain to build
`https://<project>.<sub>.workers.dev` (route.js:107-128), then
`createProxyPool` (`@/models`, route.js:131-138) with
`type:"cloudflare"`.

Live third-party API + FormData/Blob + DB — js_only. The
`RELAY_WORKER_CODE` constant is a deploy artifact string; it is data,
not portable logic (the deployed worker runs in Cloudflare's runtime,
not in this process).

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: sibling of
netlify-deploy/vercel-deploy (already assessed js_only) — keep JS.
