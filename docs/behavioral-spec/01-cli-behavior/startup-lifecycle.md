# Startup Lifecycle — `9router` launcher

Primary source: `reference/9router/cli/cli.js` (945 lines, read in full).
Supporting: `cli/hooks/sqliteRuntime.js`, `cli/hooks/trayRuntime.js`,
`cli/src/cli/utils/launcherProcess.js`.

## Sequence overview (verified)

```
cli.js entry
├─ args = argv.slice(2)                                    [cli.js:78]
├─ if "xai video"        → xaiVideo.run → exit(code)        [cli.js:82–91]
├─ if "connect"|"show"   → command run → exit(code)         [cli.js:96–105]
├─ ensureSqliteRuntime({silent:true})   [best-effort]       [cli.js:110]
├─ ensureTrayRuntime({silent:true})     [best-effort]       [cli.js:113]
├─ parse launcher flags (port/host/…)                       [cli.js:146–198]
├─ if skipUpdate && !trayMode && !stdin.isTTY → trayMode    [cli.js:201–204]
├─ serverPath = cli/app/custom-server.js ?? cli/app/server.js
│   missing → error + exit(1)                               [cli.js:552–564]
├─ startupSpinner "Starting 9router v<ver>..."              [cli.js:591]
├─ updatePromise = checkForUpdate()  (parallel, ≤8s)        [cli.js:592,486–530]
├─ stopPreviousInstance(port)                              [cli.js:593,571–588]
│   └─ deferred: killProxyByPidFile + killTunnelByPidFile
│      + killCloudflaredByAppPort (setImmediate)            [cli.js:575–579]
│   └─ stopRecordedInstance(readPidRecord(launcher.pid))    [cli.js:581]
│   └─ if port still in use → killAllAppProcesses +         [cli.js:585–587]
│      killProcessOnPort
└─ startServer(updatePromise)                               [cli.js:595,646–945]
    ├─ warn if host==0.0.0.0 (network-exposed)              [cli.js:652–655]
    ├─ spawnServer(): spawn(node, [--max-old-space-size=6144,
    │   serverPath], {cwd: standaloneDir, detached:true,
    │   stdio, env:{...env,PORT,HOSTNAME}})                 [cli.js:663–689]
    ├─ writePidRecord(launcher.pid)                         [cli.js:685–687]
    ├─ waitServerReady(port) poll (150ms interval, 15s max) [cli.js:11–27,802]
    ├─ trayMode? → initTrayIcon after ready, SIGHUP ignored [cli.js:770–798]
    └─ else → initTrayIcon + interface-menu loop            [cli.js:800–890]
```

## Behavior `CLI-START-01` — Runtime self-heal (SQLite)

- **Description:** Before parsing flags, the launcher ensures SQLite runtime
  deps exist under `<dataDir>/runtime/node_modules`: `sql.js@1.14.1`
  (wasm validity-checked) and `better-sqlite3` (version gated on Node major:
  `13.0.3` for Node ≥22 N-API build, else `12.6.2`). Installs via
  `npm install --global=false --no-audit --no-fund --prefer-online`
  (180 s timeout; `--no-save --ignore-scripts` for better-sqlite3 on N-API).
  Creates `<dataDir>/runtime/package.json` (`9router-runtime`, private).
- **Source:** `cli/hooks/sqliteRuntime.js` — `getDataDir` 18–23,
  `ensureRuntimeDir` 33–48, `ensureSqliteRuntime` 139–162,
  `npmInstall`/`runNpmInstall` 98–125, binary validation 59–82,
  `buildEnvWithRuntime` 166–172.
- **Trigger:** every launcher start AND `npm install -g 9router`
  (postinstall, `hooks/postinstall.js:8–18`; skipped when
  `npm_command === "exec"` i.e. `npx 9router …`).
- **Inputs:** `DATA_DIR` env or platform default; Node version.
- **Processing:** check `sql.js` wasm presence (bundled `app/node_modules`
  or runtime dir) → reinstall if missing; check `better-sqlite3` package +
  native binary magic bytes (ELF/Mach-O/PE) → reinstall if absent/invalid.
- **Outputs:** files under `<dataDir>/runtime/`; `NODE_PATH` env injected
  into the spawned server child = `runtime/node_modules` +
  `app/node_modules` + existing `NODE_PATH` (`buildEnvWithRuntime`,
  `cli.js:672`).
- **Side effects:** may run `npm install` at runtime (network), writes to
  data dir; warns to stderr on failure but never throws (cli.js wraps in
  try/catch, silent:true).
- **Dependencies:** `npm`/`npm.cmd` on PATH; network for first run.
- **Error cases:** install failure → warning with summarized reason
  (`summarizeNpmError` 85–96) and manual retry hint; sql.js failure tolerated
  (fallback chain in server: bun:sqlite → better-sqlite3 → node:sqlite →
  sql.js — see `src/lib/db/driver.js`, per CLAUDE.md).
- **Edge cases:** glibc vs musl detection for linuxmusl prebuilds
  (`isGlibcRuntime` 54–56); `linuxmusl` platform key at line 61.
- **Verification:** VERIFIED (source read; not executed).
- **Test evidence:** none found specifically for sqliteRuntime (UNKNOWN).
- **OpenProxy comparison:** **N/A — INTENTIONAL_CHANGE.** Rust links SQLite
  natively; no runtime npm installs. Equivalent concern = data-dir
  compatibility (`~/.openproxy` vs `~/.9router`) — see configuration.md.
- **Rust migration requirements:** none functionally; ensure data dir layout
  supports migration of existing `~/.9router` installs if desired.

## Behavior `CLI-START-02` — Runtime self-heal (system tray)

- **Description:** Ensures `systray2@2.1.4` in runtime node_modules on
  macOS/Linux (skipped entirely on Windows — PowerShell NotifyIcon instead).
  Always evicts legacy `systray` package. chmod +x the Go tray binary.
  On darwin/arm64, downloads a pinned native arm64 `tray_darwin_release`
  binary from a GitHub release, verifies SHA-256
  (`487e3c36…881c81`), Mach-O arm64 magic, caches-busts
  `~/.cache/node-systray/<ver>`; failure cooldown 24 h via
  `.tray-arm64-attempt` marker.
- **Source:** `cli/hooks/trayRuntime.js` — `ensureTrayRuntime` 228–250,
  `cleanupLegacySystray` 46–64, `ensureArm64TrayBin` 177–211,
  `downloadFile`/`sha256File`/`isArm64MachO` 99–167, cooldown helpers
  125–150.
- **Trigger:** every launcher start (silent) + postinstall.
- **Inputs:** platform/arch; network for arm64 binary.
- **Outputs:** `systray2` under `<dataDir>/runtime/node_modules`; optional
  arm64 binary overlay; console notes on download (at most once/24 h fail,
  once ever success).
- **Side effects:** npm install, curl download, file deletes in cache dir.
- **Dependencies:** `curl` (darwin), npm, GitHub release URL.
- **Error cases:** install fail → warning, tray disabled; arm64 download
  fail → falls back to x86_64 binary (needs Rosetta 2).
- **Verification:** VERIFIED.
- **OpenProxy comparison:** **MISMATCH — no tray equivalent found** in
  `reference/openproxy/src` (no tray/autostart modules seen in `src/cli`
  listing). INTENTIONAL_CHANGE candidate or gap — flag for owner.
- **Rust migration requirements:** if tray parity is required, need a Rust
  tray solution (e.g. `tray-icon` crate) — significant scope; otherwise
  document as dropped feature.

## Behavior `CLI-START-03` — Update check (parallel, non-blocking)

- **Description:** `checkForUpdate()` fetches
  `https://registry.npmjs.org/9router/latest` with 3 s timeout and an 8 s
  safety timeout; resolves the newer version string only if semver-greater
  than `pkg.version`, else null. Runs concurrently with
  `stopPreviousInstance`; result awaited only inside the menu loop
  (`cli.js:805`). `--skip-update` short-circuits to null.
- **Source:** `cli.js:486–530` (`checkForUpdate`), `cli.js:592`,
  `cli.js:621–623` (menu item "Update to vX"), `cli.js:813–824` (update
  choice → prints `npm i -g 9router@latest --prefer-online`, cleanup,
  killAllAppProcesses, exit 0 after 200 ms).
- **Trigger:** every launcher start unless `--skip-update`.
- **Inputs:** none (hardcoded registry URL + pkg name/version).
- **Processing:** HTTPS GET, JSON parse, `compareVersions` (210–218).
- **Outputs:** version string or null; on user selection prints install
  command — **no self-update is performed**.
- **Side effects:** one HTTPS request to npm registry.
- **Dependencies:** network; `https` module.
- **Error cases:** any error/timeout → resolve(null) silently.
- **Edge cases:** response not JSON → null; equal/older version → null.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** UNKNOWN — no npm-registry check exists (Rust
  binary; version from build.rs). If OpenProxy has its own update mechanism
  (`update-openproxy.sh` exists at repo root — shell script, not in-binary)
  → PARTIAL/UNKNOWN. Flag: 9router's "update" is advisory-only; parity may
  be trivial (print upgrade instructions).
- **Rust migration requirements:** decide whether to keep an update check;
  if yes, target OpenProxy's release channel, not npm.

## Behavior `CLI-START-04` — Standalone build presence check

- **Description:** Before spawning, verify `cli/app/custom-server.js` (or
  `cli/app/server.js`) exists; else print error and exit 1.
- **Source:** `cli.js:552–564`.
- **Trigger:** launcher path only.
- **Outputs:** `Error: Standalone build not found.` +
  `Please run 'npm run build:cli' first.` → `exit(1)`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** N/A (single binary always contains server).
- **Unresolved questions:** none.

## Behavior `CLI-START-05` — Readiness probe

- **Description:** `waitServerReady(port)` polls `net.connect` to
  `127.0.0.1:port` every 150 ms until success or 15 000 ms deadline;
  resolves boolean. Used in tray mode and before the interface menu.
  Note: success = TCP accept, not HTTP health.
- **Source:** `cli.js:11–27` (function), `cli.js:779` (tray),
  `cli.js:802` (menu path).
- **Trigger:** after `spawnServer()`.
- **Outputs:** spinner stop; proceeds regardless of `true`/`false`? —
  `.then()` runs either way (resolves boolean but return value unused at
  779/802) → **menu shows even if probe timed out**. PARTIAL note: probe
  failure is not handled distinctly.
- **Side effects:** outbound TCP connects to localhost.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** OpenProxy binds in-process (`src/main.rs:464`
  `TcpListener::bind`) — no probe needed; PARTIAL concept parity via
  `server start` endpoint sidecar (`write_endpoint`, main.rs:476–480).
- **Unresolved questions:** whether a timed-out probe still enters the menu
  loop (code suggests yes — `waitServerReady(port).then(async () => {...})`
  ignores the boolean). VERIFIED by reading: the `.then` callback does not
  check the resolved value.

## Behavior `CLI-START-06` — Interface menu loop

- **Description:** After readiness, resolve update promise, init tray icon,
  then loop `showInterfaceMenu` → actions: `update` (print npm command,
  cleanup, exit), `web` (openBrowser dashboard URL, pause for Enter),
  `terminal` (`startTerminalUI(port)` — returns on Back), `hide`
  (enable autostart; macOS keeps process + ignores SIGHUP; Win/Linux spawn
  detached `cli.js --tray --skip-update -p <port>` then cleanup+exit),
  `exit` (cleanup + exit 0). Errors inside loop → cleanup + exit 1.
- **Source:** `cli.js:599–641` (menu), `cli.js:809–890` (loop),
  `cli.js:832–833` (terminalUI), `cli.js:840–877` (hide flow),
  `terminalUI.js:66–121`.
- **Trigger:** non-tray launcher mode with TTY (enquirer menus need TTY —
  behavior on non-TTY without --tray is UNKNOWN; `selectMenu` likely
  throws → caught at 885–889 → cleanup+exit 1).
- **Inputs:** keyboard via enquirer (`utils/input.js`), API client calls
  (`api/client.js`) for endpoint/tunnel status in menu subtitle.
- **Outputs:** console UI; browser opens; detached bg process on hide.
- **Side effects:** writes autostart entries (see tray-autostart.md),
  spawns bg `cli.js --tray`, kills server on hide (cleanup before bg
  process claims port).
- **Dependencies:** `utils/input.js` (enquirer), `utils/display.js`,
  `utils/endpoint.js` → `api/client.js` → HTTP to localhost server with
  `x-9r-cli-token`.
- **Error cases:** menu error → exit 1; update choice → exit 0 after
  printing command.
- **Verification:** VERIFIED (code read). Non-TTY menu behavior UNKNOWN.
- **OpenProxy comparison:** **MISMATCH** — OpenProxy has no interactive
  menu/tray; `openproxy` with no subcommand boots the server directly and
  optionally opens the browser (`src/main.rs:517–537`). INTENTIONAL_CHANGE
  likely (headless-first Rust CLI) — confirm with owner.
- **Rust migration requirements:** N/A unless interactive mode is a
  required feature; otherwise document as dropped.

## Behavior `CLI-START-07` — Tray-only mode (`--tray` / auto-tray)

- **Description:** `--tray` (or auto-tray when `--skip-update` + non-TTY):
  prints banner + server URL, starts boot spinner, waits for port, then
  `initTrayIcon` with `onReady`/`onError` reporting; removes all SIGHUP
  listeners and installs a no-op so terminal close doesn't kill it. Returns
  from `startServer` — process stays alive via tray child + event loop.
- **Source:** `cli.js:770–798`; tray init at 748–767; SIGHUP handling at
  771–773.
- **Trigger:** `--tray` flag; `--skip-update` with `!process.stdin.isTTY`
  (post-update relaunch path, comment line 200); "Hide to Tray" on macOS.
- **Inputs:** none beyond startup args.
- **Outputs:** console banner; tray icon; server keeps running headless.
- **Side effects:** spawns systray2/PowerShell tray; ignores SIGHUP.
- **Dependencies:** tray runtime (see CLI-START-02), `src/cli/tray/tray.js`.
- **Error cases:** tray init failure → `onError` prints "No tray icon — the
  server keeps running" + reason (cli.js:789–793); server still runs.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH — no tray mode (see CLI-START-02/06).
- **Unresolved questions:** how the tray-less `--tray` process terminates
  on Windows without SIGHUP — relies on tray Quit → onQuit → cleanup →
  exit(0) (`cli.js:754–759`). If tray fails AND no TTY, process may run
  until killed — UNKNOWN lifecycle edge.

## Behavior `CLI-START-08` — Child env & stdio contract

- **Description:** Server child spawned with `env = {...buildEnvWithRuntime(
  process.env), PORT: String(port), HOSTNAME: host}`; cwd = `cli/app`
  (standaloneDir); `detached:true`, `windowsHide:true`,
  `--max-old-space-size=6144`. stdio: `showLog ? "inherit" : ["ignore",
  "ignore","pipe"]` — default hides stdout entirely and pipes stderr into a
  50-line ring buffer (`crashLog`) for crash reporting.
- **Source:** `cli.js:663–689` (spawnServer), `cli.js:660–661,677–683`
  (ring buffer), `sqliteRuntime.js:166–172` (NODE_PATH).
- **Trigger:** every spawn/restart.
- **Inputs:** launcher env (incl. `TRAY_MODE`, `DATA_DIR`, proxy vars,
  secrets), resolved port/host.
- **Outputs:** child stderr captured (default) or inherited (`--log`).
- **Side effects:** `NODE_PATH` mutation for child only; PID record write.
- **Error cases:** spawn error → `server.on("error")` → tryRestart
  (see server-process.md).
- **Verification:** VERIFIED.
- **OpenProxy comparison:** PARTIAL — OpenProxy runs in-process; logging via
  `tracing` + `ConsoleLogMakeWriter` into shared buffer
  (`src/main.rs:404–413`), `RUST_LOG` env filter. No child env contract.
  9router `--log` ≈ OpenProxy `-v`/`RUST_LOG` (different mechanism).
- **Unresolved questions:** whether child inherits `NODE_OPTIONS` etc. —
  yes via `...process.env` spread (VERIFIED).

## Behavior `CLI-START-09` — Process exit paths summary

- **Description:** All launcher exits funnel through `cleanup()` (kill tray,
  MITM pidfile, tunnel pidfiles, `SIGKILL` server pid + process group
  `-pid`) then `process.exit`. Restart path is the exception (respawn).
  See shutdown-signals.md for signal detail.
- **Source:** `cli.js:694–746`, `cli.js:878–889`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** PARTIAL — in-process shutdown via
  `state.shutdown_signal` + `tokio::select!` (`src/main.rs:541–552`);
  OS signals rely on default disposition (no explicit SIGINT/SIGTERM
  handler found in main.rs — UNKNOWN whether axum/tokio installs one;
  tokio does NOT auto-handle SIGINT unless `tokio::signal` used, and no
  `tokio::signal` usage seen → default terminate). MISMATCH risk: graceful
  shutdown semantics differ.
- **Unresolved questions:** does OpenProxy flush SQLite/usage on SIGINT?
  (UNKNOWN — needs `src/db` shutdown audit.)
