# deno-deploy — src/app/api/proxy-pools/deno-deploy/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/proxy-pools/deno-deploy/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 175-LOC route
(`src/app/api/proxy-pools/deno-deploy/route.js`). Sole export `POST`
(route.js:47) deploys a Deno Deploy relay: requires `{denoToken,
orgDomain}`, defaults `projectName` to `relay-${Date.now().toString(36)}`
(route.js:50-52), POSTs `/v2/apps` with `custom.kind:"9router-relay"`
label and dynamic runtime entrypoint `main.ts` (route.js:67-95),
deploys the embedded `DENO_RELAY_CODE` asset (route.js:6-45) via
`/v2/apps/{id}/deploy` (route.js:99-124 — on failure it DELETEs the
app, route.js:116-119), polls `/v2/revisions/{id}` every 2s up to 30
attempts until status leaves queued/building (route.js:129-144),
requires `succeeded` else cleanup+500 (146-155), builds
`https://${projectName}.${orgSlug}.deno.net` from
`orgDomain.split(".")[0]` (route.js:157-158), then `createProxyPool`
(`@/models`, route.js:161-168) with `type:"deno"`.

Live third-party API + timers (`setTimeout` poll) + DB — js_only.
`DENO_RELAY_CODE` is a deploy artifact string (runs on Deno Deploy, not
here). Sibling of cloudflare/netlify/vercel deploy routes — all
js_only.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: keep JS.
