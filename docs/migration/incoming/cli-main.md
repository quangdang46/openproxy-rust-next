# cli-main — cli/cli.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/cli.js` (847 LOC, 0 exports) | n/a | local | no (n/a) | n/a — no crate | BLOCKED |

Notes: Assessment only. The `9router` CLI entry point — commander-style
arg parsing, spawns the server/tray, env setup, update checks. Top-level
side effects + child_process/fs/env IO throughout; no exported function
API for the bridge to grab. `rust-anything bridge` would refuse
("exports no functions").

Stays JS permanently — it IS the launcher; the gateway it spawns is the
migrated surface. Sibling units: `cli/src/cli/` → `cli-terminal-ui`,
`cli/src/cli/api/` → `cli-api`, `cli/src/cli/commands/` →
`cli-commands.md`, `cli/src/cli/menus/` → `cli-menus`,
`cli/src/cli/utils/` → `cli-utils`, `cli/hooks/` → `cli-hooks`,
`cli/scripts/` → `cli-scripts.md`, `cli/src/cli/tray/` → `cli-tray.md`.
