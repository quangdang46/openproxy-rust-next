# cli-menus — cli/src/cli/menus/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/src/cli/menus/` (`showApiKeysMenu`, `showCliToolsMenu`, `showCombosMenu`, `showProvidersMenu`, `showSettingsMenu` — all js_only) | none | local | no (pending enable) | diff n/a (0 cases), gate fail | PARTIAL |

Notes: CJS TUI menus (~1.9k LOC) — every export is an interactive menu
loop: stdin `prompt`/`confirm`/`pause` (`cli/src/cli/utils/input.js`),
ANSI render helpers, `api/client` calls, `process.exit` paths. No pure
exported function exists to record (helpers like `formatDate` live in
`cli/src/cli/utils/`, a different unit). `record` produced 0 cases;
gate fails on empty recording + js_only stubs — same shape as
`cli-terminal-ui`. Do NOT enable; nothing portable here.
