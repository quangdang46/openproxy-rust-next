# cline-settings — src/app/api/cli-tools/cline-settings/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/cline-settings/` (`GET`, `POST`, `DELETE`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases; gate fails "no recorded cases" | BLOCKED |

Notes: Agent-14. 118 LOC route (`route.js`). All three exports are
fs/child_process/env IO: `checkInstalled` shells out to `which`/`where`
via `execAsync` and `fs.access` on `~/.cline/data/globalState.json`;
`readJson` tolerates JSONC via regex strip; `has9RouterConfig` is a
private pure helper (not exported). GET/POST/DELETE all hit
`~/.cline/data/{globalState,secrets}.json` and return `NextResponse`.

Evidence: `rust-anything record` fails at module load —
`ERR_MODULE_NOT_FOUND: js/9router/node_modules/next/server` (Next.js not
importable in plain Node; same class of failure as agent-09's route
units). All exports moved to `js_only` in rust-anything.json with
reasons; port.rs stubs return `Err("js_only: …")`; crate builds.
Scaffold kept (kilo-settings precedent) so the js_only metadata survives
for the orchestrator. Orchestrator: dashboard CLI-tool config glue —
recommend keeping JS permanently; if ever ported, extract
`has9RouterConfig` + the JSONC-tolerant `readJson` as pure helpers first.
