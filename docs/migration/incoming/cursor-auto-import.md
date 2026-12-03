# cursor-auto-import — src/app/api/oauth/cursor/auto-import/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/cursor/auto-import/` (`GET` js_only) | n/a (route handler) | local | no (pending enable) | diff n/a (0 cases), gate fail — empty recording | PARTIAL |

Notes: Single exported GET: probes fs for Cursor `state.vscdb` candidates
(`os.homedir`, `process.env.APPDATA/LOCALAPPDATA`, `fs.access`), Linux
`which cursor` check, then better-sqlite3 → `sqlite3` CLI subprocess →
manual-paste fallback, all wrapped in `NextResponse.json`. Entirely IO/env-
bound; private helpers (`getCandidatePaths`, `normalize`,
`extractTokensVia*`) are not module exports so have no bridge surface.
`GET` marked js_only; port.rs keeps a stub only so lib.rs compiles.
Gate fails only on `ported` (stub) + `behavior` (0 recorded cases) —
expected for a fully js_only unit (same as api-auth-oidc-start).
`tests/unit/oauth-cursor-auto-import.test.js`: 8/8 fail — all 8 are
catalogued in `tests/__baseline__/known-fails.txt` (pre-existing, JS
untouched). Enable is safe later: js_only export re-exports the JS original.
