# require-login — src/app/api/settings/require-login/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/settings/require-login/` (`GET` — js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record 0 cases, gate fail (recording/behavior only — IO export) | PARTIAL |

Notes: Sole export `GET` (route.js:4) calls `getSettings()` (SQLite via `@/lib/localDb`) and returns `NextResponse.json` — pure IO, correctly js_only. `record` cannot even import the module (`next/server` has no ESM `exports` map; Node ESM resolution fails — same for every `src/app/api/**` unit). All other gate items pass (fmt/clippy/build). Nothing portable remains; enable is a no-op for this crate.
