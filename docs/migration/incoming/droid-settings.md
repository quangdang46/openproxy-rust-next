# droid-settings — src/app/api/cli-tools/droid-settings/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/droid-settings/` (`GET`, `POST`, `DELETE`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-11. 185-LOC route
(`src/app/api/cli-tools/droid-settings/route.js`): `GET` (line 56),
`POST` (line 85), `DELETE` (line 175) manage Factory Droid CLI settings.
Every export does `child_process.exec` (`which`/`where droid`,
route.js:17-34), `fs` read/write of `~/.factory/settings.json`
(route.js:13-14, 37-48, 101-162) and `os.homedir()`/`os.platform()` —
machine-state IO. POST's customModels merge/reorder logic (route.js:
115-159) is embedded in the fs handler and unexported; `has9RouterConfig`
(route.js:51-54) is module-private. All exports js_only; the portable
pieces are not part of the export contract.

Evidence: `rust-anything record` fails at module load —
`ERR_MODULE_NOT_FOUND: js/9router/node_modules/next/server`. Scaffold
crate removed; no coverage faked. Orchestrator: dashboard CLI-tool
config glue — keep JS unless the product surface is reimplemented; if
ported later, extract the settings-merge pure helpers first.
