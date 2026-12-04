# cli-tray — cli/src/cli/tray/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/src/cli/tray/` (3 files, 0 exports) | n/a | local | no (n/a) | n/a — no crate | BLOCKED |

Notes: Assessment only. System-tray UI + autostart management — all
process/fs/env IO, no exported function API.

| File | Contents | Verdict |
|---|---|---|
| `autostart.js` | OS login-item registration (registry/launchd/plist writes) | js_only |
| `tray.js` | tray icon/menu orchestration, spawns server process | js_only |
| `trayWin.js` | Windows tray native bits | js_only |

Stays JS — desktop-integration layer, not portable business logic.
Sibling CLI units already assessed: `cli-terminal-ui`, `cli-menus`,
`cli-utils`, `cli-api`, `cli-hooks` (see incoming fragments).
