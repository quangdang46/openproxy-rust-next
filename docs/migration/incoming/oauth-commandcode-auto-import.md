# oauth-commandcode-auto-import — src/app/api/oauth/commandcode/auto-import/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/commandcode/auto-import/` (`GET`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 81-LOC route
(`src/app/api/oauth/commandcode/auto-import/route.js`). Sole export
`GET` (route.js:24) scans candidate credential files —
`~/.commandcode/auth.json` plus `%APPDATA%/commandcode/auth.json` on
win32 (module-private `getCandidatePaths`, route.js:6-18) — via
`fs/promises` `access`/`readFile`, parses JSON, extracts
`apiKey`/`userId`/`userName`/`keyName`/`authenticatedAt`, and returns
`{found, ...}` or a `found:false` + checked-paths error. Pure fs/env
IO — js_only; `getCandidatePaths` and the apiKey trim/validation
(route.js:57-63) are module-private, not exported.

Evidence: `import('next/server')` → `ERR_MODULE_NOT_FOUND` under plain
Node. Scaffold not kept; no coverage faked. Orchestrator: credential
auto-import is inherently host-IO — keep JS.
