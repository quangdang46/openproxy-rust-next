# opencode-settings — src/app/api/cli-tools/opencode-settings/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/opencode-settings/` (`GET`, `POST`, `PATCH`, `DELETE`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-11. 249-LOC route
(`src/app/api/cli-tools/opencode-settings/route.js`): `GET` (line 78),
`POST` (line 112), `PATCH` (line 201), `DELETE` (line 237) manage the
opencode CLI config at `~/.config/opencode/opencode.json`. Every export
does `child_process.exec` (`which`/`where opencode`, route.js:33-50),
`fs` read/write of the JSONC config (route.js:15-16, 55-75),
`resolveCliApiKey` (`../resolveApiKey.js`, credential/env IO) and
`NextResponse`. Pure-ish private helpers (`buildEffortVariants`,
route.js:22-31, via `open-sse/providers/thinkingLevels.js`) are
unexported and only reachable through the IO handlers. All exports
js_only.

Evidence: `rust-anything record` fails at module load —
`ERR_MODULE_NOT_FOUND: js/9router/node_modules/next/server`. Scaffold
crate removed; no coverage faked. Orchestrator: this is a TOP-PRIORITY
product surface (CLI tools config) but it is inherently local-fs/process
glue — recommend keeping JS; if the dashboard is ever reimplemented in
Rust the config merge logic (`provider["9router"].models` merge,
subagent block, variant preservation) is the part worth extracting.
