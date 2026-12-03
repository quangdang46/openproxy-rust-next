# headroom-proxy — src/app/api/headroom/proxy/[...path]/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/headroom/proxy/[...path]/` (no crate — bridge refused) | n/a (Next.js route) | local | no (n/a) | n/a | BLOCKED |

Notes: `rust-anything bridge` fails: "unit exports no functions" — the route exports `const GET = proxy` style aliases to one private async `proxy()` plus a private `dynamic` const; the bridge only detects function-declaration exports. The unit is 100% IO anyway (getSettings, fetch proxying with hop-by-hop header filtering, NextResponse, dashboard HTML rewrite) — nothing portable. Pure helpers (HOP_BY_HOP_HEADERS set, buildTargetUrl, forwardedHeaders, rewriteDashboardHtml) are module-private; if the orchestrator wants them ported they would need a hand-scaffolded crate or a bridge improvement for const-alias exports. Recommend: leave JS, no crate.
