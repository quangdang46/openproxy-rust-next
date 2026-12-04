# cli-commands — cli/src/cli/commands/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/src/cli/commands/` (4 files) | n/a | local | no (n/a) | n/a — no crate | BLOCKED |

Notes: Coverage-map fragment. 3 of 4 command files already have crates;
`connect.js` is uncovered and IO-bound. All commands are CLI
orchestration (spawn/configure external tools) — nothing portable at
unit level.

| File | Crate | Status |
|---|---|---|
| `connectTools.js` | `rust/cli-cmd-connectTools` | ported |
| `show.js` | `rust/cli-cmd-show` | ported |
| `xaiVideo.js` | `rust/cli-cmd-xaiVideo` | ported |
| `connect.js` | — | js_only |

`connect.js`: interactive `connect` command — prompts, fs config writes,
process spawning. Stays JS.
