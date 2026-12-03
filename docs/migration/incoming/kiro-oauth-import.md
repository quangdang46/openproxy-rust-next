# kiro-oauth-import — src/app/api/oauth/kiro/import/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/kiro/import/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases; gate fails "no recorded cases" | BLOCKED |

Notes: Agent-14. 58 LOC route (`route.js`). `POST` validates
`refreshToken` (string required → 400), branches IDC vs social on
`clientId && clientSecret`, calls `KiroService.refreshToken` (live AWS
OIDC network), `extractEmailFromJWT`, then `createProviderConnection`
(DB write) with `providerSpecificData` authMethod `idc`/`imported`.

Evidence: `next/server` + `@/models` + `@/lib/oauth/services/kiro`
unimportable under plain Node → record impossible. Export js_only;
stub port.rs; crate builds; gate fails only on "no recorded cases".
Orchestrator: OAuth import is live-network + DB — keep JS; the reusable
Kiro token logic lives in `src/lib/oauth/services/kiro` (own unit).
