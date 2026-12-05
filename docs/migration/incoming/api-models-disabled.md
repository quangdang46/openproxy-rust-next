# api-models-disabled — src/app/api/models/disabled/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/models/disabled/` (`GET`, `POST`, `DELETE` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: All three exports are Next.js route handlers over
`@/lib/disabledModelsDb` (`getDisabledModels`/`disableModels`/`enableModels`)
+ `NextResponse.json`/`console.log` — DB-backed, not bridgeable → all
`js_only`. `exports: []`; port.rs holds compiling `unimplemented!` stubs.
`record` produces 0 cases (all exports js_only — verified "Recorded 0
cases"). Gate: all checks pass except `recording`/`behavior` (expected).
`enable` must NOT be run.
