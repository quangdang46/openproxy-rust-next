# models-index — src/models/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/models/` (no exports; pure re-export barrel) | n/a | local | no | n/a — not bridgeable | PARTIAL |

Notes: `src/models/index.js` is a 38-line barrel that only re-exports 30 functions from `@/lib/localDb` (`getProviderConnections` … `isCloudEnabled`). `rust-anything bridge` refuses it: "unit exports no functions; bridge a unit with an exported function API". There is zero portable logic in this unit — the real implementations live in `src/lib/localDb.js` / `src/lib/db/` (plan units `src/lib/`, `src/lib/db/`, `src/lib/db/repos/` — all `caution` wave, owned by other work). No crate created; nothing to enable. If the orchestrator wants a tracking row, treat this unit as covered-by-`src/lib/db` units rather than a port target.
