# Shutdown, Signals & Process Lifecycle Endpoints

Primary sources:
- `reference/9router/cli/cli.js` lines 694–746, 813–824, 878–889
- `reference/9router/src/app/api/shutdown/route.js` (24 lines, full)
- `reference/9router/custom-server.js` lines 31–47 (SIGINT/SIGTERM once-handlers)
- `reference/9router/src/dashboardGuard.js` (ALWAYS_PROTECTED list)

## Behavior `CLI-SIG-01` — Launcher signal handlers

- **Description:** Inside `startServer`, three handlers registered on the
  **launcher** process:
  - `SIGINT` → if not shutting down: set flag, print "\nExiting...",
    `cleanup()`, `setTimeout(exit(0), 100)`.
  - `SIGTERM` → same minus the print.
  - `SIGHUP` → same as SIGTERM.
  - `uncaughtException` → print "Error: <msg>" unless shutting down
    (does NOT exit — keeps running).
  - All guarded by `isShuttingDown` (first signal wins).
- **Source:** `cli.js:720–746`.
- **Trigger:** OS signals to launcher process (Ctrl+C → SIGINT;
  `kill`/service stop → SIGTERM; terminal close → SIGHUP).
- **Inputs:** signal.
- **Processing:** `cleanup()` = killTray + killProxyByPidFile +
  killTunnelByPidFile + `SIGKILL` server pid + `SIGKILL` process group
  `-server.pid` (see process-management.md CLI-PROC-06); then exit 0
  after 100 ms.
- **Outputs:** "Exiting..." (SIGINT only); exit code 0.
- **Side effects:** SIGKILL — server child gets **no graceful shutdown**;
  in-flight requests dropped; SQLite writes may be mid-flight (WAL should
  recover).
- **Error cases:** second signal during shutdown ignored (flag).
- **Edge cases:** `process.kill(-server.pid)` only valid because child is
  `detached` (own process group on POSIX); on Windows negative-PID kill
  likely throws → caught.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH — no explicit signal handlers found
  in `src/main.rs`; tokio does not auto-trap SIGINT/SIGTERM unless
  `tokio::signal` is used (no usage seen in main.rs). Default disposition
  terminates the process — similar net effect (no graceful child kill
  needed since in-process) BUT: no cleanup hooks (endpoint sidecar file,
  PID files, DB flush) run on signal → PARTIAL risk. `shutdown_signal`
  exists only for the HTTP `/api/shutdown` path (main.rs:541). Round-2
  should grep `tokio::signal|ctrl_c|shutdown_signal` across `src/`.
- **Rust migration requirements:** implement `tokio::signal::ctrl_c()` +
  SIGTERM (unix) graceful shutdown via axum `with_graceful_shutdown`,
  remove endpoint sidecar on exit, flush DB — decide INTENTIONAL_CHANGE
  vs parity.
- **Unresolved questions:** whether OpenProxy registers signal handlers
  elsewhere (`src/server`, `src/cli/server.rs`) — UNKNOWN.

## Behavior `CLI-SIG-02` — SIGHUP special-casing (tray/background modes)

- **Description:**
  - Tray-only mode (`--tray` or auto-tray): `process.removeAllListeners(
    "SIGHUP")` then installs **no-op** SIGHUP handler — terminal close
    must not kill the background tray process (`cli.js:771–773`).
  - "Hide to Tray" on macOS: same remove+noop (`cli.js:848–849`).
  - Normal foreground mode: SIGHUP → cleanup + exit (CLI-SIG-01).
- **Source:** `cli.js:728–746` (handlers), `771–773`, `845–858`.
- **Trigger:** SIGHUP.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** N/A — no tray/background mode.
- **Rust migration requirements:** N/A unless background mode ported
  (e.g. `openproxy server start --detach` → check `src/cli/server.rs`).
- **Unresolved questions:** does OpenProxy detach mode ignore SIGHUP?
  UNKNOWN.

## Behavior `CLI-SIG-03` — Tray Quit path

- **Description:** Tray menu "Quit" → `handleClick(MENU_INDEX.QUIT)`:
  prints "👋 Shutting down...", calls `onQuit` (launcher-provided →
  isShuttingDown=true, print, cleanup, exit 0 after 100 ms —
  `cli.js:754–759`), then `killTray()` and a redundant
  `setTimeout(exit(0),500)` (`tray.js:111–116`). `killTray` does graceful
  IPC quit → SIGTERM 800 ms → SIGKILL 1600 ms escalation for the Go tray
  child (`tray.js:334–381`).
- **Source:** `cli/src/cli/tray/tray.js:98–117,334–381`; `cli.js:749–767`.
- **Trigger:** user clicks Quit in tray menu.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH — no tray.
- **Unresolved questions:** none.

## Behavior `CLI-SIG-04` — HTTP `POST /api/shutdown`

- **Description:** Dev-only shutdown endpoint:
  - `NODE_ENV === "production"` → 403 "Not allowed in production".
  - Requires `Authorization: Bearer <SHUTDOWN_SECRET>`; missing secret or
    mismatch → 401.
  - On success: returns `{success:true,"Shutting down..."}` then
    `process.exit(0)` after 500 ms.
  - Route is in `ALWAYS_PROTECTED` (dashboardGuard) — requires JWT even
    when `requireLogin` disabled. `/api/shutdown` is in ALWAYS_PROTECTED
    but NOT in LOCAL_ONLY_PATHS → any authenticated session (incl. remote)
    could shut down a non-production instance.
- **Source:** `src/app/api/shutdown/route.js:4–23`;
  `src/dashboardGuard.js` ALWAYS_PROTECTED array.
- **Trigger:** HTTP POST.
- **Inputs:** `SHUTDOWN_SECRET` env; Authorization header; session auth
  (dashboardGuard tail partially read → PARTIAL).
- **Outputs:** JSON response; process exit 0.
- **Side effects:** whole server process exits (in CLI standalone the
  child exits 0 → launcher `close` handler exits 0 — clean chain,
  VERIFIED via `cli.js:899–903`).
- **Error cases:** 403 production / 401 bad secret.
- **Verification:** VERIFIED (route + guard list); middleware tail PARTIAL.
- **OpenProxy comparison:** PORTED — `state.shutdown_signal` +
  `tokio::select!` in `src/main.rs:539–552` with comment "9router parity:
  POST with valid SHUTDOWN_SECRET stops the server". OpenProxy presumably
  has an equivalent route (`src/server/api` unread → PARTIAL). Rust has
  no NODE_ENV — check whether the production-block was ported or dropped
  (potential MISMATCH, flag).
- **Rust migration requirements:** verify OpenProxy `/api/shutdown`
  exists, requires secret + auth, decide production-gating equivalent.
- **Unresolved questions:** exact OpenProxy shutdown route path/auth;
  whether `SHUTDOWN_SECRET` env name is reused.

## Behavior `CLI-SIG-05` — Exit-code propagation chain

- **Description:** Server child exit code propagates: `close` handler →
  `process.exit(code || 0)` when clean or shutting down. Non-zero →
  restart loop instead. Launcher menu errors → exit 1. Subcommand
  failures → exit 1 (or 130 on Ctrl+C at prompt, connect.js:267).
- **Source:** `cli.js:899–905`, `cli.js:885–889`; `connect.js:265–270`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** PARTIAL — subcommands return exit codes via
  `std::process::exit` (`src/main.rs` pattern throughout); server errors
  propagate via `anyhow::Result` → non-zero. Reasonable parity.
- **Unresolved questions:** none.

## Behavior `CLI-SIG-06` — `uncaughtException` policy

- **Description:** Launcher prints `Error: <msg>` for uncaught exceptions
  but does **not** exit (unless shutting down, when it stays silent).
  Keeps launcher alive across menu bugs; server child unaffected.
- **Source:** `cli.js:722–725`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH — Rust panics in async tasks are
  contained by tokio; no direct equivalent.
- **Unresolved questions:** none.

## Behavior `CLI-SIG-07` — Docker/production lifecycle

- **Description:** `Dockerfile` runs the standalone server directly
  (`docker run -p 20128:20128 -e DATA_DIR=/app/data`), NOT via cli.js —
  no launcher, no tray, no PID file, no update check. `start.sh` is a
  convenience script (`docker stop/rm/build/run`).
  `isRestrictedEnvironment()` detects Codespaces/Docker
  (`cli.js:471–483`) — defined but no call site found in `cli.js` →
  likely dead code → PARTIAL.
- **Source:** `Dockerfile` (head read), `start.sh`, `cli.js:471–483`.
- **Verification:** PARTIAL (Dockerfile CMD/ENTRYPOINT not read).
- **OpenProxy comparison:** OpenProxy has its own `Dockerfile` +
  `install.sh`/`install.ps1` + `update-openproxy.sh` — different
  distribution; PARTIAL parity unknown.
- **Unresolved questions:** Dockerfile CMD/ENTRYPOINT; whether
  `isRestrictedEnvironment` is called anywhere repo-wide (needs grep).
