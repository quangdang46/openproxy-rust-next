# usage-providers — src/app/api/usage/providers/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/providers/` (`GET` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 41-LOC route (`route.js`). Sole export `GET` (:10) calls
`getDistinctProviders()` (`@/lib/requestDetailsDb` :2 — DISTINCT column
query to avoid parsing large JSON blobs, comment :12-13) and
`getProviderNodes()` (`@/lib/localDb` :3), then maps ids to display
names via node map → `getProviderByAlias`/`AI_PROVIDERS`
(`@/shared/constants/providers` :4) and returns
`NextResponse.json({providers})`. DB + constants IO → js_only; the
name-resolution loop (:22-31) is inline, not exported. No scaffold
crate exists for this unit — nothing to port. Keep JS.
