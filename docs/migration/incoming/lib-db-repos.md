# lib-db-repos — src/lib/db/repos/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/db/repos/` (`mergeWithDefaults` ported — `settingsRepo.js:79`; 65 repo exports js_only) | behavioral-spec/05-data-behavior | local | no (pending enable) | record 42 cases; diff not run; no .node binary | PARTIAL |

Notes: `rust-anything.json` unit is the whole `src/lib/db/repos/` directory
(10 repo files: aliasRepo, apiKeysRepo, combosRepo, connectionsRepo,
disabledModelsRepo, nodesRepo, pricingRepo, proxyPoolsRepo,
requestDetailsRepo, settingsRepo). Only one pure export is portable:
`mergeWithDefaults` (settingsRepo.js:79) — deep-merges user settings over
`DEFAULT_SETTINGS`, ported in `src/port.rs` (~300 LOC incl. the
`DEFAULT_SETTINGS` literal and the `HEADROOM_URL` env read via `OnceLock`,
matching JS module-load semantics).

js_only (65 exports): every repo CRUD function is async over the SQLite
adapter (`getAdapter()`), in-memory `global._*` counters with `setTimeout`
(usageRepo), or reachable only through the `__test__` export object
(requestDetailsRepo `sanitizeHeaders` — not a named export, invisible to
the bridge). None of that crosses the JSON wire; it stays JS permanently.

Status: recorded (42 cases) but never diffed or built — no
`.rust-anything/diff.json`, no `.node` binary. Enable is blocked anyway
until the IO-bound repo surface has a real-API design (the unit is
inherently IO-bound; only the settings merge is a candidate for a typed
API).
