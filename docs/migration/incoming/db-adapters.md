# db-adapters — src/lib/db/adapters/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/db/adapters/` (4 files, 4 exports) | behavioral-spec — db area | local | no (n/a) | n/a — no crate | BLOCKED |

Notes: Assessment only. The adapter fallback chain (`driver.js`:
bun:sqlite → better-sqlite3 → node:sqlite → sql.js) is inherently
runtime/driver-bound — each file wraps a different native/wasm SQLite
driver. None of it can cross the N-API bridge.

| File | Driver | Verdict |
|---|---|---|
| `betterSqliteAdapter.js` | `better-sqlite3` native dep | js_only |
| `bunSqliteAdapter.js` | `bun:sqlite` builtin | js_only |
| `nodeSqliteAdapter.js` | `node:sqlite` builtin | js_only |
| `sqljsAdapter.js` | `sql.js` wasm | js_only |

If the DB layer is ever ported to Rust wholesale (e.g. `rust/lib-db`
extension), the adapters are replaced by a single Rust SQLite driver —
there is no incremental per-file port value here.
