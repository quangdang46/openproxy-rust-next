# cowork-settings — src/app/api/cli-tools/cowork-settings/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/cowork-settings/` (0 ported; `GET`,`POST`,`DELETE` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 0 cases (all exports js_only); diff n/a; gate fail — behavior only | PARTIAL |

Notes: 387-LOC route (`route.js`, `"use server"`). `GET` (:244) probes
Claude Desktop install dirs (`fs.access` over `getCandidateRoots()`/
`getAppInstallPaths()`, :53-88), reads `_meta.json` + applied config
JSONC (`readJson` strips trailing commas, :199-209) and derives
`has9Router`/active plugin lists. `POST` (:311) writes Cowork 3p config
(`SECURITY_RELAX` profile :37-48, `buildManagedMcpServers` from
`@/shared/constants/coworkPlugins`, `injectAuthHeaders` with a
machine-id-derived CLI token :17-32) plus `operonSkipMcpApprovals` in
`config.json` (`writeSkipApprovals` :229-242) and legacy 1p cleanup.
`DELETE` (:371) resets the applied config. Everything is fs/env/
crypto/process IO → js_only. Pure-ish private helpers
(`buildLocalBridgeEntries` :156-179, `buildCustomEntries` :182-190,
`SECURITY_RELAX` const) are not exported → not bridge-recordable.
Scaffold `rust/cowork-settings`: port.rs holds compiling `Err("js_only: …")` stubs; gate passes all checks except `behavior` (0 cases — nothing portable). Do NOT enable. Keep JS.
