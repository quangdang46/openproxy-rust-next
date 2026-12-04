# usage-providers — src/app/api/usage/providers/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/providers/` (0 ported; `GET` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 0 cases (all exports js_only); diff n/a; gate fail — behavior only | PARTIAL |

Notes: 41-LOC route (`route.js`). Sole export `GET` (:10) calls
`getDistinctProviders()` (`@/lib/requestDetailsDb` :2 — DISTINCT column
query to avoid parsing large JSON blobs, comment :12-13) and
`getProviderNodes()` (`@/lib/localDb` :3), then maps ids to display
names via node map → `getProviderByAlias`/`AI_PROVIDERS`
(`@/shared/constants/providers` :4) and returns
`NextResponse.json({providers})`. DB + constants IO → js_only; the
name-resolution loop (:22-31) is inline, not exported. Scaffold `rust/usage-providers` exists (bridged later); port.rs holds a compiling `Err("js_only: …")` stub; gate passes all checks except `behavior` (0 cases — nothing portable). Do NOT enable. Keep JS.
