# api-providers-id — src/app/api/providers/[id]/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/providers/[id]/` (`GET`, `PUT`, `DELETE`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-12. 159-LOC route
(`src/app/api/providers/[id]/route.js`). All three exports are
Next.js route handlers doing DB IO via `@/models`
(`getProviderConnectionById`, `updateProviderConnection`,
`deleteProviderConnection`, `getProxyPoolById` — route.js:64-173),
`request.json()` body parsing, and `NextResponse.json` responses —
js_only by the brief's rules; nothing pure is exported.

Module-private helpers `normalizeProxyConfig` (route.js:10),
`normalizeProxyPoolUpdate` (route.js:37, itself async/DB-bound via
`getProxyPoolById`) and `shouldMergeProviderSpecificData`
(route.js:58) are not part of the export contract. The genuinely
reusable pure-ish logic — providerSpecificData merge ordering and the
AWS `sessionToken` "" → keep / null → delete rule (route.js:130-150) —
is embedded in `PUT`, not exported; if ever needed it should be
extracted into a lib unit first.

Evidence: `rust-anything record` fails at module load —
`ERR_MODULE_NOT_FOUND: js/9router/node_modules/next/server` (Next 16
dropped the `next/server` export-map entry; plain Node cannot import
the route). Scaffold crate removed; no coverage faked.
Orchestrator: this is the Providers-page core surface — keep JS
unless the dashboard route layer itself is reimplemented.
