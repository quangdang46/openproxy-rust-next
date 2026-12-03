# api-cli-tools-jcode-settings — src/app/api/cli-tools/jcode-settings/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/jcode-settings/` (`GET`, `POST`, `DELETE`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-09. 174 LOC route handler
(`src/app/api/cli-tools/jcode-settings/route.js`). All three exports are
filesystem/process/env IO: `checkJcodeInstalled` shells out to
`which`/`where` via `child_process.exec` (route.js:24-27) and does
`fs.access` on `~/.jcode`; `readConfig`/`writeConfig` read/write
`~/.jcode/config.toml` through `confbox` TOML parse/stringify
(route.js:40-42, 66-67); `readProviderEnv`/`writeProviderEnv` do the same
for `$XDG_CONFIG_HOME/jcode/provider-9router.env` (route.js:72-108);
POST/DELETE additionally call `fs.mkdir` and `request.json()`.
Bridge auto-marked POST/DELETE js_only; GET is equally IO-bound
(machine-state dependent: `os.homedir()`, `process.env.XDG_CONFIG_HOME`,
exec result) and was moved to js_only as well.

The only pure helper, `has9RouterConfig` (route.js:48-62), is module-
private — not part of the export contract, so it is not portable surface.

Evidence: `rust-anything record` fails at module load —
`ERR_MODULE_NOT_FOUND: js/9router/node_modules/next/server` (Next.js is
not importable in plain Node). Scaffold crate removed; no coverage faked.
Orchestrator: this is dashboard CLI-tool config glue; keep JS unless the
product surface itself is reimplemented. If ever ported, the pure pieces
worth extracting are the `.env` file parser/serializer and
`has9RouterConfig` — neither is exported today.
