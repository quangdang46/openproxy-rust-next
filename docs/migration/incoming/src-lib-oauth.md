# src-lib-oauth — src/lib/oauth/ (coverage note, no new crate)
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/oauth/` — already covered: `kiroExternalIdp.js` → `rust/kiro-external-idp` (RUST_PASS), `providerHelpers.js` → `rust/oauth-provider-helpers` (RUST_PASS); `providers.js` is a 1-line `export * from "./providers/index.js"` barrel whose target dir is owned by other units | behavioral-spec — oauth area | local | yes (existing) | see module-status.md rows for both crates | RUST_PASS (pre-existing) |

Notes: Agent-20 skipped bridging — all bridgeable files in this unit already have passing crates. `providers.js` barrel re-exports `./providers/` which is NOT in this unit's file list (other assignments own it). No action needed.
