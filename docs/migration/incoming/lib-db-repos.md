# lib-db-repos — src/lib/db/repos/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/db/repos/` (`mergeWithDefaults` ported — `settingsRepo.js:79`; 65 repo exports js_only) | behavioral-spec/05-data-behavior | local | no (pending enable) | record 42 cases (12 generated + 30 curated `--inputs` in `record-inputs.jsonl`); diff 42/42; gate pass; `.node` built | PARTIAL |

Notes: `rust-anything.json` unit is the whole `src/lib/db/repos/` directory
(11 repo files). The bridge initially marked **all 66 exports portable** —
the analyzer cannot see `await getAdapter()` IO — so 65 were hand-moved to
`js_only` and `refresh` regenerated bindings for the single real export.
`port.rs` (~330 LOC) implements `mergeWithDefaults`
(settingsRepo.js:79): `{...DEFAULT_SETTINGS, ...(raw||{})}` object spread
(including string/array/typed-array index keys, per-UTF-16-unit string
spread, and wire markers `$undefined`/`$num`/`$bigint`/`$utf16`/`$map`/
`$set`/`$date`/`$bytes`/`$buffer`), the `undefined`-fill loop with the
`outboundProxyEnabled` back-compat special case (JS `trim()` =
White_Space + U+FEFF), and the `capacityAdapter.*.models`
`oc/mimo-v2.5-free → oc/mimo-v2.6-flash-free` rewrite. `DEFAULT_SETTINGS`
is built as an ordered `Map` (the `json!` literal hit the macro recursion
limit); `DEFAULT_HEADROOM_URL` (`process.env.HEADROOM_URL ||
"http://localhost:8787"`, settingsRepo.js:5) is read once via `OnceLock`
to match JS module-load semantics — record/diff ran with `HEADROOM_URL`
unset.

js_only (65 exports): every repo CRUD function is async over the SQLite
adapter (`getAdapter()`), `trackPendingRequest` mutates
`global._pendingRequests`/`_pendingTimers` with `setTimeout`, and
`requestDetailsRepo.js` `sanitizeHeaders` is reachable only via
`export const __test__` (not a named export — invisible to the bridge).
None of that crosses the JSON wire; it stays JS.

**Duplicate-implementation flag (AGENTS rule 5):** `mergeWithDefaults`
is ALSO ported by the file-level crate `rust/settings-repo`
(`rust-anything.json` unit `src/lib/db/repos/settingsRepo.js`, 26/26
diff, fragment `incoming/settings-repo.md`). Two crates now own the same
export. Before `enable`, pick ONE owner — this crate covers the whole
repos unit (keeps the other 10 files' js_only classification in one
place); `settings-repo` is narrower. Do not wire both into JS. Neither
crate is referenced from `js/9router` today.
