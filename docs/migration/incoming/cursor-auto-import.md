# cursor-auto-import — src/app/api/oauth/cursor/auto-import/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/oauth/cursor/auto-import/` (`GET` — 0 ported, 1 js_only) | n/a (Next.js route) | local | no (pending enable) | record 0 cases, diff n/a, gate fail (recording+behavior only) | js_only |

Notes: `GET` (route.js:177) probes the filesystem (`fs.access`,
`os.homedir`), spawns `sqlite3`/`which` via `child_process`, reads Cursor's
`state.vscdb` via better-sqlite3, and returns `NextResponse.json`. Private
helpers (`getCandidatePaths`, `normalize`, `extractTokensVia*`) are not
module exports — no bridge surface. All gate checks pass except
`recording`/`behavior` (zero recordable cases). Fixed a generated-lib.rs
`unused_mut` clippy warning by hand (refresh would regenerate it). Do NOT
`enable`.
