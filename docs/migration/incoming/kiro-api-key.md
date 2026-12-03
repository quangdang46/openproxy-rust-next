# kiro-api-key — src/app/api/oauth/kiro/api-key/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/kiro/api-key/` (`POST`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases; gate fails "no recorded cases" | BLOCKED |

Notes: Agent-14. 60 LOC route (`route.js`). `POST` validates `apiKey`
(non-empty string → 400), calls `KiroService.validateApiKey` against the
Amazon Q model catalog (live network; upstream body deliberately not
reflected — SSRF hardening comment at route.js:56-59), extracts optional
JWT email, persists via `createProviderConnection` with
`authMethod:"api_key"`, `expiresAt` = now + 365d.

Evidence: `next/server` + `@/models` + kiro service unimportable under
plain Node → record impossible. Export js_only; stub port.rs; crate
builds; gate fails only on "no recorded cases". Orchestrator: keep JS —
live credential validation + DB write.
