# lib-db — src/lib/db/ root files (agent-16 assignment)
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/db/` (`buildCreateTableSql`) | behavioral-spec/05-data-behavior/database-schema.md | local | no (pending enable) | diff 120/120, gate pass | PARTIAL |

Notes: Windows re-verify: fingerprint refreshed via `record` + restored
curated cases.jsonl (120 kept); diff 120/120, gate all-pass. Root files only — `adapters/`, `helpers/`, `migrations/`, `repos/` are
separate units (other crates/agents). 120 recorded cases (31 hand-written
`--inputs` covering real TABLES-shaped defs + edge shapes; the generated
cases all hit the `columns`-missing error path). Ported the one pure export
`buildCreateTableSql` (`schema.js:161`), incl. `Object.entries` JS key
ordering, string/array/typed-array `columns` coercion, and `primaryKey`
truthiness. `js_only` (14): everything else is SQLite/fs/env/clock IO —
`driver.js` adapter chain (`getAdapter`, `getAdapterSync`), `paths.js`
(`ensureDirs`), `migrate.js` (`runMigrationOnce`, `MigrationAborted`,
`importWithAssertion` internals), `backup.js` (all 4), `index.js`
(`exportDb`, `importDb`, `initDb`), `version.js` (`getAppVersion`,
`timestampSlug` — default arg `new Date()` + local-time fields need tz).
Sub-crates `db-helpers`/`db-migrations` already exist for the child dirs.
