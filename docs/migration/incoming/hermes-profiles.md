# hermes-profiles — src/app/api/cli-tools/hermes-profiles/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/hermes-profiles/` (`GET` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 17-LOC route (`route.js`). Sole export `GET` (:9) calls
`listProfiles()` imported from `../hermes-settings/hermesProfiles.js`
(:2) — fs-based profile discovery owned by the `hermes-settings` unit —
then wraps in `NextResponse.json`. No portable surface of its own;
`dynamic = "force-dynamic"` (:4) is route config. The real logic is
assessed under `hermes-settings` (see `hermes-settings.md`). Scaffold
`rust/hermes-profiles` exists unmodified. Keep JS.
