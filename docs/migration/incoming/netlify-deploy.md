# netlify-deploy — src/app/api/proxy-pools/netlify-deploy/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/proxy-pools/netlify-deploy/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases; gate fails "no recorded cases" | BLOCKED |

Notes: Agent-14. 128 LOC route (`route.js`). `POST` runs a 4-step Netlify
deploy via `@/lib/network/netlifyRelay.js` helpers (`netlifyHeaders`,
`buildRelayFunctionZip`, `buildIndexFile`, `pollDeployReady`,
`buildRelayUrl`): create site (422→409 name-taken hint), digest deploy,
conditional file/function uploads from `required`/`required_functions`,
poll ready, then `createProxyPool` (DB write, type `netlify`). Private
helpers `sanitizeSiteName` (lowercase alnum+hyphen, `relay-<ts36>`
fallback) and `readError` are not exported.

Evidence: `next/server` + `@/models` + netlifyRelay unimportable under
plain Node → record impossible. Export js_only; stub port.rs; crate
builds; gate fails only on "no recorded cases". Orchestrator: keep JS —
live deploy orchestration + DB; `sanitizeSiteName` is the only pure
helper and is module-private.
