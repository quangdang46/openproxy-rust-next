# antigravity-mitm — src/app/api/cli-tools/antigravity-mitm/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/antigravity-mitm/` (`GET`,`POST`,`DELETE`,`PATCH` — all js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record 0 cases, gate fail (recording/behavior only — IO exports) | PARTIAL |

Notes: All 4 route handlers drive `@/mitm/manager` (cert generation, server spawn/kill, per-tool DNS via sudo, encrypted password cache) + `getSettings`/`updateSettings` + `process.platform`/`getuid` checks — IO/process, correctly js_only. Portable private helpers not exported (not bridge-recordable): `normalizeMitmRouterBaseUrlInput` (route.js:21 — trim, strip trailing `/`, `new URL` parse, http/https-only, throws `Error("Invalid MITM router URL")`/`"MITM router URL must use http or https"`), `getPassword`, `requiresSudoPassword`, `checkIsAdmin`, `checkPrivilege`. Real-API follow-up candidate for the URL normalizer only; everything else is process-bound. Module unimportable under Node ESM (`next/server`). All other gate items pass.
