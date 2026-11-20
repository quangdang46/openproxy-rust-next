# System Tray & Autostart

Primary sources (all read):
- `reference/9router/cli/src/cli/tray/tray.js` (404 lines, full)
- `reference/9router/cli/src/cli/tray/trayWin.js` (89 lines, head read)
- `reference/9router/cli/src/cli/tray/autostart.js` (306 lines, full)
- `reference/9router/cli/src/cli/tray/tray.ps1` (exists; PowerShell NotifyIcon script — not read)
- `reference/9router/cli/cli.js` lines 749–798, 835–877
- `reference/9router/cli/hooks/trayRuntime.js` (see startup-lifecycle.md CLI-START-02)

## Behavior `CLI-TRAY-01` — Tray support detection

- **Description:** `isTraySupported()`: platform ∈ {darwin, win32, linux};
  on linux additionally requires `process.env.DISPLAY` set. Unsupported →
  `initTray` calls `onError(new Error("no graphical session
  (DISPLAY/WAYLAND_DISPLAY unset)"))` and returns null.
- **Source:** `tray.js:32–41,51–62`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH — no tray code in OpenProxy.
- **Unresolved questions:** whether WAYLAND_DISPLAY alone (no DISPLAY)
  disables tray on Wayland-only sessions → per code, yes (only DISPLAY
  checked) — VERIFIED quirk.

## Behavior `CLI-TRAY-02` — Tray backends per platform

- **Description:**
  - Windows → `initWindowsTray` → `trayWin.js` spawns
    `powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle
    Hidden -File tray.ps1 -IconPath icon.ico -Tooltip <tip>`; JSON lines
    on stdout; `click` events → `handleClick(index)`.
  - macOS/Linux → `initUnixTray` → `resolveSystray()` prefers
    `systray2` (runtime dir → package node_modules), falls back to legacy
    `systray`; `chmodTrayBin` ensures +x; `new SysTray({menu, copyDir:
    true})`; icon = base64 of `icon.png` (fallback embedded 1×1 green
    PNG); `isTemplateIcon:false`.
- **Source:** `tray.js:15–26` (icon), `122–149` (Windows),
  `163–199` (resolve/chmod), `249–327` (Unix init),
  `trayWin.js:1–60` (spawn + readline click parsing).
- **Verification:** VERIFIED (trayWin.js read to line 60; rest is kill/
  controller boilerplate — PARTIAL for tail).
- **OpenProxy comparison:** MISMATCH — no tray.
- **Rust migration requirements:** if ported, `tray-icon` crate or
  platform-native (NSStatusItem/NotifyIcon/SNI) — large scope; recommend
  INTENTIONAL_CHANGE/drop unless required.
- **Unresolved questions:** `tray.ps1` menu rendering details (unread).

## Behavior `CLI-TRAY-03` — Tray menu items & click handling

- **Description:** Menu = 4 items: `[0] "9Router (Port <port>)"` disabled
  status, `[1] "Open Dashboard"`, `[2] "Enable Auto-start"` /
  `"✓ Auto-start Enabled"` (state from `isAutoStartEnabled()`),
  `[3] "Quit"`. Click → `handleClick`: dashboard → `openBrowser(
  http://localhost:<port>/dashboard)`; autostart → toggle via
  `enableAutoStart`/`disableAutoStart` then `update-item`; quit → see
  CLI-SIG-03.
- **Source:** `tray.js:67–117`; `autostart.js:47–109`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH.
- **Unresolved questions:** none.

## Behavior `CLI-TRAY-04` — Tray readiness handshake (systray2)

- **Description:** systray2's Go child writes one handshake line to
  stdout; `ready()` resolves only then. `initUnixTray` bounds it with
  `TRAY_READY_TIMEOUT_MS = 3000` → `onError`; on Linux, `linuxTrayHint`
  runs `ldd` on the binary and appends "missing shared libraries" +
  libappindicator/libayatana remediation hint when detected.
- **Source:** `tray.js:10,200–247,289–319`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH.
- **Unresolved questions:** none.

## Behavior `CLI-TRAY-05` — `killTray()` escalation

- **Description:** Returns Promise. Windows: `instance.kill()` resolve.
  Unix: graceful `{type:"exit"}` IPC → SIGTERM at 800 ms → SIGKILL at
  1600 ms → poll fallback every 50 ms until 3 s deadline. Prevents ghost
  NSStatusItem on macOS menubar.
- **Source:** `tray.js:334–381`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH.
- **Unresolved questions:** none.

## Behavior `CLI-TRAY-06` — Autostart enable/disable/status

- **Description:** `enableAutoStart(cliPath)`:
  - Guards: platform ∈ {darwin,win32,linux}; linux requires `DISPLAY`.
  - Resolves cli.js path via `getCliJsPath` (explicit arg → argv[1] if
    basename `cli.js` → `__dirname/../../../cli.js`); null → return false
    (no broken entries).
  - macOS: writes `~/Library/LaunchAgents/com.9router.autostart.plist`
    running `<node> <cli.js> --tray --skip-update`, RunAtLoad, logs to
    `/tmp/9router.log`/`.error.log`, PATH env; `launchctl unload`+`load
    -w` unless current process IS the launchd agent (`isAgentSelfMacOS`
    compares `launchctl list` PID to `process.pid` — avoids killing
    self on toggle).
  - Windows: writes `%APPDATA%\Microsoft\Windows\Start Menu\Programs\
    Startup\9router.vbs` → `WshShell.Run "<node>" "<cli.js>" --tray
    --skip-update", 0, False` (hidden).
  - Linux: writes `~/.config/autostart/9router.desktop` with
    `Exec=<node> <cli.js> --tray --skip-update`, `X-GNOME-Autostart-
    enabled=true`.
  - `disableAutoStart` removes plist/vbs/desktop (+ `launchctl unload`
    on macOS unless self).
  - `isAutoStartEnabled`: macOS requires plist file AND `launchctl list`
    success; Windows checks vbs exists; Linux checks desktop exists.
- **Source:** `autostart.js:26–40` (path resolution), `47–61` (enable
  guards), `84–109` (status), `127–139` (self-check), `141–215` (macOS),
  `239–264` (Windows), `268–300` (Linux).
- **Trigger:** tray menu autostart toggle; "Hide to Tray" menu choice
  (`cli.js:840–843` calls `enableAutoStart(__filename)` unconditionally
  — errors swallowed).
- **Inputs:** cli.js path; OS.
- **Outputs:** OS autostart registration; boolean success.
- **Side effects:** writes home-dir config files; runs `launchctl`.
- **Error cases:** all swallowed → false; no exceptions propagate.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH — no autostart. OpenProxy
  `server start --detach` is the closest analog (daemonization, not OS
  autostart) → PARTIAL concept.
- **Rust migration requirements:** N/A unless desktop integration is a
  goal; document as dropped feature or INTENTIONAL_CHANGE.
- **Unresolved questions:** whether "Hide to Tray" enabling autostart
  every time is intended (code does it unconditionally — VERIFIED).
