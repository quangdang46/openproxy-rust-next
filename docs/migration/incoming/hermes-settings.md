# hermes-settings — src/app/api/cli-tools/hermes-settings/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/cli-tools/hermes-settings/` (22 pure exports ported; `dirExists`, `isProfileHome`, `listProfiles`, `GET`, `POST`, `DELETE` js_only) | behavioral-spec — cli-tools area | local | no (pending enable) | diff 1718/1718 (re-recorded cases), gate not re-run this pass | PARTIAL |

Notes: Crate `rust/hermes-settings` already existed (bridged for this
unit); `src/port.rs` is fully implemented — no `unimplemented!`/`todo!`.
Ported: all of `hermesYaml.js`'s pure string/regex YAML-block helpers
(`parseModelBlock`, `upsertModelBlock`, `upsertDelegationBlock`,
`removeDelegationBlock`, `upsertAuxRole`, `removeAuxRole`,
`parseAuxRoles`, `parseDelegationBlock`, `removeModelBlock`,
`upsertEnvVar`, `removeEnvVar`, `has9RouterConfig`, `isCustomBlock`,
`parseSttBlock`, `is9RouterStt`, `buildSttBlock`, `upsertStt9Router`,
`removeStt9Router`, `buildModelBlock`, `buildDelegationBlock`,
`buildAuxRoleBlock`, `auxRoleRe`) plus pure path/name helpers from
`hermesProfiles.js` (`getHermesRoot`, `getProfilesRoot`,
`isValidProfileName`, `resolveHermesHome`). js_only: `dirExists`,
`isProfileHome`, `listProfiles` (fs.stat/readdir IO,
hermesProfiles.js:48-112) and the `GET`/`POST`/`DELETE` Next.js route
handlers (route.js:106/193/270 — request.json, fs writes, `which`/`where`
exec, NextResponse). `hermes_settings.node` was stale vs sources; rebuilt
via `rust-anything build`, then `rust-anything diff` → **1718/1718 cases
match** (env RUST_ANYTHING_NOW_MS=1700000000000 RUST_ANYTHING_SEED=1).
Sibling unit `src/app/api/cli-tools/hermes-profiles/` already assessed
(`hermes-profiles.md`). Enable safe for the pure exports later; route
handlers must stay JS.

Gate re-run (post-commit): every check passes (fmt, clippy, tests, unsafe,
lockfile, ported, size 1.8x, panics, build, api, behavior 1718/1718) EXCEPT
`error cases` — a tooling false positive. `error_paths.rs::body()` scans
brace-depth from each export's line, so the brace-less arrow exports
`getHermesRoot` (hermesProfiles.js:19) and `isValidProfileName` (:22) absorb
`resolveHermesHome`'s body (:31-46) and inherit its `throw` at :38. Neither
function can ever throw in JS (`root || path.join(homedir(),…)`;
`typeof name === "string" && RE.test(name) && …`), so no recorded error case
can exist — needs an upstream rust-anything fix (expression-bodied arrow
detection) or an accepted gate exception.

Oracle hygiene: `record`/`diff` run under a per-invocation scratch cwd
(`rust-anything-app-unit-<pid>-<n>`), so the two recorded
`resolveHermesHome("x", <relative-root>)` cases baked a record-time tempdir
into `path.resolve` output and could never re-match. `cases.jsonl` and
`.rust-anything/record-inputs.json` were patched to use absolute roots
`C:/hermes-fixed-root{,-x}` with expected outputs computed by executing the
real `hermesProfiles.js`; re-running `record` regenerates the flaky
relative-root inputs unless the input generator is likewise pinned.
