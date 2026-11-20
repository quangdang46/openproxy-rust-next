# Module Status Tracker

One row per migration PR. Update in the same PR that migrates a module.

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/db/migrations/` (`latestVersion`) | behavioral-spec/05-data-behavior | local | yes | diff 1/1, gate pass | RUST_PASS |
| `src/lib/modelCatalog/` (`build`) | behavioral-spec/04-core-engine (model-resolution area) | local | yes | diff 88/88, gate pass | RUST_PASS |

Notes:

- `src/lib/modelCatalog/`: only the pure `build(catalog, entries)` function
  was ported. `getSyncState`, `syncModelCatalog`, `startModelCatalogSync`
  stay in TS (`js_only` in `rust/model-catalog/rust-anything.json`) —
  they need fs/network/timers/env, tracked for a later Rust runtime.
- Next.js route handlers returning `Response` objects are NOT portable via
  the JSON-value bridge (recordings capture `{}`); they need a
  `{status, headers, body}` contract — see `docs/migration/decisions.md`.
