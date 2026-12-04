# db-repos — src/lib/db/repos/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/db/repos/` (11 files, 66 exports; `mergeWithDefaults` ported) | behavioral-spec — db area | local | no (pending enable) | diff 42/42 (12 generated + 30 curated `--inputs`), gate pass | PARTIAL |

**Duplicate flag:** `mergeWithDefaults` is also ported by the
file-level crate `rust/settings-repo` (fragment `incoming/settings-repo.md`,
26/26 diff). Pick ONE owner before `enable` — see
`incoming/lib-db-repos.md`.

Notes: Crate `rust/lib-db-repos` (unit `src/lib/db/repos/`, root
`js/9router`). The bridge initially marked **all 66 exports portable** —
the analyzer cannot see `await getAdapter()` IO — so 65 were hand-moved to
`js_only` in `rust-anything.json` and `refresh` regenerated bindings for
the single real export. `port.rs` keeps only `merge_with_defaults`
(settingsRepo.js:79): `{...DEFAULT_SETTINGS, ...(raw||{})}` spread
(incl. string/array/typed-array index keys, UTF-16 unit strings, wire
markers), the `undefined`-fill loop with the `outboundProxyEnabled`
back-compat special case (JS `trim()` = White_Space + U+FEFF), and the
`capacityAdapter.*.models` `oc/mimo-v2.5-free → oc/mimo-v2.6-flash-free`
rewrite. `DEFAULT_HEADROOM_URL` (`process.env.HEADROOM_URL ||
"http://localhost:8787"`, settingsRepo.js:5) is read once via `OnceLock`
to match JS module-load semantics — record/diff ran with `HEADROOM_URL`
unset.

| File | Contents | Verdict |
|---|---|---|
| `aliasRepo.js` (68) | model-alias + custom-model CRUD | js_only (SQLite via `getAdapter()`) |
| `apiKeysRepo.js` (89) | API-key CRUD incl. key hashing | js_only (SQLite) |
| `combosRepo.js` (73) | combo CRUD | js_only (SQLite) |
| `connectionsRepo.js` (333) | provider-connection CRUD (largest repo) | js_only (SQLite) |
| `disabledModelsRepo.js` (56) | disabled-model sets | js_only (SQLite) |
| `nodesRepo.js` (96) | provider-node CRUD | js_only (SQLite) |
| `pricingRepo.js` (108) | pricing get/update/reset | js_only (SQLite) |
| `proxyPoolsRepo.js` (103) | proxy-pool CRUD | js_only (SQLite) |
| `requestDetailsRepo.js` (224) | request-detail persistence; `sanitizeHeaders` is pure (line 61) but reachable only via `export const __test__ = { sanitizeHeaders }` (line 71) — not a named function export, so the bridge cannot record it without a JS source change | js_only (DB); `sanitizeHeaders` ~10 LOC portable-but-unreachable |
| `settingsRepo.js` (145) | settings get/update; **`mergeWithDefaults` ported** (line 79) — ALSO in `rust/settings-repo` (duplicate, resolve before enable) | `mergeWithDefaults` → `rust/lib-db-repos` (+ `rust/settings-repo`); rest js_only (SQLite) |
| `usageRepo.js` (815) | usage history/stats + `statsEmitter` global + `trackPendingRequest` (`setTimeout` + `global._pendingRequests`/`_pendingTimers`, line 154) | js_only (DB + mutable module state); `maskApiKey` (line 6) pure but unexported |

Remaining portable-but-unreachable surface (needs a JS export change,
forbidden during migration): `sanitizeHeaders` (~10 LOC),
`maskApiKey` (~6 LOC), plus the `__test__` re-exports in
`cli/src/cli/commands/connect.js`. Everything else is genuinely IO-bound.
