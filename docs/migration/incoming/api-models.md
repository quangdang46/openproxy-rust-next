# api-models — src/app/api/models/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/models/` (`GET`, `PUT` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Both exports are Next.js route handlers. `GET` merges AI_MODELS +
custom models with aliases/disabled/capabilities from `@/models`,
`@/lib/disabledModelsDb`, `@/shared/constants/*`, `open-sse/providers/
capabilities.js`; `PUT` writes model aliases via `setModelAlias`. All data
access is DB/NextResponse — not bridgeable → all `js_only` per
api-models-alias/api-health convention. `exports: []`; port.rs holds
compiling `unimplemented!` stubs (never reached — `index.cjs` re-exports
the JS originals). `record` runs cleanly and produces 0 cases (verified:
"Recorded 0 cases") — nothing portable to record. Every gate check passes
except `recording`/`behavior` (impossible with zero portable exports).
`enable` must NOT be run — nothing to switch on.
