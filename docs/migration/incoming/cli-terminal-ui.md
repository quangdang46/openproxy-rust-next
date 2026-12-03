# cli-terminal-ui — cli/src/cli/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/src/cli/` (`startTerminalUI` (js_only) ported) | behavioral-spec/04-core-engine | local | no (pending enable) | diff n/a (0 cases), gate fail | PARTIAL |

Notes: CJS module; only startTerminalUI exported — api client + interactive menus (IO/TTY). Pure renderHeader(port,keys,tunnel) is not exported so it cannot be bridged without touching JS source (forbidden). exports:[], startTerminalUI js_only; gate fails only on empty recording. Do NOT enable.
