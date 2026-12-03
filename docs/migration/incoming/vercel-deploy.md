# vercel-deploy — src/app/api/proxy-pools/vercel-deploy/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/proxy-pools/vercel-deploy/` (0 ported; `POST` js_only) | behavioral-spec (route handlers, ADR-0003) | local | no (pending enable) | diff n/a (0 cases), gate fail | PARTIAL |

Notes: Single-export Next.js route handler — `request.json()`, `fetch()` to api.vercel.com (deploy + project PATCH + `pollDeployment` timers), `createProxyPool` DB write: all IO, stays JS per ADR-0003 (Response records as `{}`, unverifiable). `exports: []`, `POST` registered in `js_only`; port.rs holds a compiling `Err("js_only: …")` stub so bindings build. Gate passes every check except `recording`/`behavior` — impossible with zero portable exports (same shape as existing `auth-status`, `api-health` crates). `enable` must NOT be run for this unit — there is nothing to switch on.
