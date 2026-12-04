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
