# devin-settings — src/app/api/cli-tools/devin-settings/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/devin-settings/` (`GET` js_only) | n/a (Next.js route) | local | no (pending enable) | record 0 cases; gate 16 pass / FAIL recording+behavior (empty cases — nothing portable) | BLOCKED |

Notes: Entire route is IO-bound (child_process `which devin`/`devin --version`, fs.access probes, os.homedir/platform, NextResponse) — correctly stays JS. `record` cannot import the module under plain node (`next/server` has no ESM subpath export in next@16.4.6); a resolve-hook stub set (stubs/, record-hooks.mjs, record-register.mjs inside the crate) was proven to work and recorded 1 real GET case before exports were emptied — kept for future use. Gate fails only on "no recorded case"/"no recorded cases to compare", inherent to a 0-export crate. `enable` is a no-op — safe.
