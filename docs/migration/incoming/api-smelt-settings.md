# api-smelt-settings — src/app/api/cli-tools/smelt-settings/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/smelt-settings/` (`GET`, `POST`, `DELETE`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-12. 123-LOC route
(`src/app/api/cli-tools/smelt-settings/route.js`). All three exports
are filesystem/process/env IO: `checkSmeltInstalled` shells out to
`which`/`where` via `child_process.exec` (route.js:18-30) and falls
back to `fs.access` on `~/.smelt/config.json`; `readConfig`/
write paths use `fs.readFile`/`fs.writeFile`/`fs.mkdir`/`fs.rm` on
`path.join(os.homedir(), ".smelt", "config.json")`
(route.js:11-15, 93-107, 117-133); POST additionally calls
`resolveCliApiKey` (`../resolveApiKey.js`) and `request.json()`.
Machine-state dependent — js_only; nothing pure is exported.

Module-private `has9RouterConfig` (route.js:33-41) is pure but not
exported — same situation as agent-09's `jcode-settings` unit; if
ever ported, extract it (plus the baseUrl `/v1` suffix normalization
at route.js:99) into a lib unit first.

Evidence: `rust-anything record` fails at module load —
`ERR_MODULE_NOT_FOUND: js/9router/node_modules/next/server`. Scaffold
crate removed; no coverage faked. Orchestrator: CLI-tool config glue;
keep JS.
