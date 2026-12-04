# scripts — scripts/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `scripts/` (5 files, 692 LOC, 0 exports) | n/a | local | no (n/a) | n/a — no crate | BLOCKED |

Notes: Assessment only. Repo maintenance/build scripts — top-level side
effects, fs/child_process IO, no exported function API. Run by developers
and CI, never inside the gateway runtime.

| File | Purpose | Verdict |
|---|---|---|
| `copy-standalone-assets.mjs` | copies assets into Next standalone output | js_only |
| `injectDisplayToRegistry.mjs` | post-processes provider registry display fields | js_only |
| `migrate-registry.mjs` | regenerates `providers/registry/index.mjs` import list | js_only |
| `test-combo-autoswitch.mjs` | manual combo test harness | js_only |
| `translate-readme.js` | README translation helper | js_only |

Stays JS permanently — dev tooling, same class as `cli/scripts/`.
