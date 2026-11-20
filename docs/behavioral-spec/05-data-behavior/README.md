# 05 — Data Behavior

Persistence layer of 9Router: SQLite storage (`src/lib/db/`), legacy JSON
import, backups, in-memory runtime state, and the usage/observability
subsystems that feed the dashboard.

Reference: 9Router @ `1855aa4` (`reference/9router`). All paths relative to
`reference/9router` unless noted. OpenProxy comparison:
`reference/openproxy` @ `0cc2282` (`src/db`, `src/server`).

## Index

- `database-schema.md` — tables, columns, indexes, PRAGMAs, data-dir layout
  (DB-DATA-*)
- `persistence.md` — driver chain, adapter API, migrations, legacy JSON
  import, backups, export/import, repos (DB-PERS-*)
- `state-management.md` — in-memory runtime state, pending requests, stats
  emitter, observability buffering, shims (DB-STATE-*)

## Cross-cutting facts

- The DB file is `data.sqlite` under `DATA_DIR/db/`; `DATA_DIR` resolves via
  `DATA_DIR` env or platform default (`%APPDATA%/9router` on Windows,
  `~/.9router` elsewhere) — `src/lib/dataDir.js`, `src/lib/db/paths.js`.
- Driver selection order (Bun: `bun:sqlite` → `sql.js`; Node: `better-sqlite3`
  → `node:sqlite` ≥22.5 → `sql.js`) — `src/lib/db/driver.js`.
- Schema is declarative (`TABLES` in `src/lib/db/schema.js`) plus a versioned
  migration chain (`src/lib/db/migrations/`); additive auto-sync adds missing
  tables/columns/indexes on every boot.
- All entities except `settings`/`usageHistory`/`usageDaily` store free-form
  JSON in a `data`/`value` column — schema changes avoid DDL where possible.
- Backward-compat shims `src/lib/localDb.js`, `usageDb.js`,
  `disabledModelsDb.js`, `requestDetailsDb.js` re-export `src/lib/db/index.js`;
  `src/models/index.js` re-exports `localDb` for `@/models` imports.
