# oauth-gitlab-pat — src/app/api/oauth/gitlab/pat/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/gitlab/pat/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 62-LOC route (`src/app/api/oauth/gitlab/pat/route.js`). Sole
export `POST` (route.js:10) reads `{token, baseUrl}` from
`request.json()`, defaults base to `https://gitlab.com`
(`GITLAB_DEFAULT_BASE`, route.js:4,24), verifies the PAT with
`fetch(${base}/api/v4/user)` + `Private-Token` header
(route.js:27-36), then persists via `createProviderConnection`
(`@/models`, route.js:39-55) with `providerSpecificData`
`{username,email,name,baseUrl,authKind:"personal_access_token"}`.
Network + DB — js_only; nothing pure exported (the base-URL
normalize `replace(/\/$/,"")` is inline).

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: keep JS.
