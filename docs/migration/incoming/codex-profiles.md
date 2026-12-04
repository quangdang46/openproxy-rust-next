# codex-profiles — src/app/api/cli-tools/codex-profiles/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/codex-profiles/` (`GET`, `POST`, `DELETE` — all js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 123-LOC route (`route.js`). Exports `GET` (:19, lists
`~/.codex/*.config.toml` via `fs.readdir`/`readFile` + `os.homedir()`),
`POST` (:60, validates name/model then `fs.mkdir`/`writeFile` a TOML
profile), `DELETE` (:99, `fs.unlink`). All fs/os/request-json/
NextResponse IO → js_only. The only pure logic — `isValidProfileName`
(:10-12, regex+length+!="config") and `isValidModel` (:14-16) — is
module-private, not exported, so not bridge-recordable (same situation
as `provider-id-models`). `dynamic = "force-dynamic"` (:6) is a Next.js
route-segment config, not portable either. Scaffold crate
`rust/codex-profiles` exists unmodified; exports are all IO-bound —
recommend js_only marking or removal per fleet convention. Orchestrator:
keep JS; profile-file CRUD stays in the dashboard process.
