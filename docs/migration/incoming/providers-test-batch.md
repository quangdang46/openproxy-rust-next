# providers-test-batch — src/app/api/providers/test-batch/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/providers/test-batch/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases; gate fails "no recorded cases" | BLOCKED |

Notes: Agent-14. 121 LOC route (`route.js`). `POST` parses
`request.json()` `{mode, providerId}`, loads
`getProviderConnections({isActive:true})` (DB), filters by mode
(provider/oauth/free/apikey/compatible/all) via private `getAuthGroup`/
`isCompatibleProvider` (which read `FREE_PROVIDERS`/`OAUTH_PROVIDERS`/
`APIKEY_PROVIDERS`/prefix constants from `@/shared/constants/providers`),
then awaits `testSingleConnection(conn.id)` per connection — live network
probes — and aggregates a summary. Helpers are module-private.

Evidence: `next/server` unimportable under plain Node → record impossible.
Export moved to `js_only`; port.rs stub; crate builds; gate fails only on
"no recorded cases". Real reusable logic lives in the providers/constants
units, covered elsewhere. Orchestrator: keep JS — batch credential probing
is inherently live-network dashboard IO.
