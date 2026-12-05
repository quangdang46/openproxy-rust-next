# codex-profiles — src/app/api/cli-tools/codex-profiles/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/codex-profiles/` (0 ported; `GET`,`POST`,`DELETE` js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record 0 cases (all exports js_only); diff n/a; gate fail — behavior only | PARTIAL |

Notes: 123-LOC route (`route.js`). Exports `GET` (:19, lists
`~/.codex/*.config.toml` via `fs.readdir`/`readFile` + `os.homedir()`),
`POST` (:60, validates name/model then `fs.mkdir`/`writeFile` a TOML
profile), `DELETE` (:99, `fs.unlink`). All fs/os/request-json/
NextResponse IO → js_only. The only pure logic — `isValidProfileName`
(:10-12, regex+length+!="config") and `isValidModel` (:14-16) — is
module-private, not exported, so not bridge-recordable (same situation
as `provider-id-models`). `dynamic = "force-dynamic"` (:6) is a Next.js
route-segment config, not portable either. Scaffold `rust/codex-profiles`: port.rs holds compiling `Err("js_only: …")` stubs; gate passes all checks except `behavior` (0 cases — nothing portable). Do NOT enable. Orchestrator: keep JS; profile-file CRUD stays in the dashboard process.
