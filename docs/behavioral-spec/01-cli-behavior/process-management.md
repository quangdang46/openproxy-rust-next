# Process Management — Previous-Instance Kill & Singleton Enforcement

Primary sources (all read in full):
- `reference/9router/cli/cli.js` lines 228–588
- `reference/9router/cli/src/cli/utils/launcherProcess.js` (186 lines, full)

## Behavior `CLI-PROC-01` — `launcher.pid` record file

- **Description:** The launcher writes a JSON record to
  `<dataDir>/launcher.pid` after spawning the server:
  `{cliPid, serverPid, port, exe}` where `exe = basename(process.execPath)`
  (e.g. `node`, `node.exe`). Write is atomic: write `launcher.pid.<pid>.tmp`
  then `renameSync`. The next launch reads it to kill exactly those PIDs
  instead of scanning all processes.
- **Source:** `cli.js:566` (`getPidFilePath(getAppDataDir())`),
  `cli.js:685–687` (write after spawn), `launcherProcess.js:13`
  (`PID_FILE_NAME="launcher.pid"`), `writePidRecord` 31–36,
  `readPidRecord` 39–55, `removePidRecordIfOwner` 57–61.
- **Trigger:** every `spawnServer()` call (initial + each restart);
  removal on `cleanup()` (only if `cliPid` matches owner).
- **Inputs:** child PID from `spawn` result; may be `null`.
- **Processing:** `readPidRecord` validates `cliPid` is a positive safe
  integer and `exe` is a non-empty string; `serverPid`/`port` validated
  loosely (invalid → null). Malformed JSON → null.
- **Outputs:** file under data dir; consumed by next launch.
- **Side effects:** filesystem write in data dir.
- **Dependencies:** none.
- **Error cases:** write failure → swallowed (try/catch, non-fatal —
  comment "next launch falls back to the port check", `cli.js:684–687`).
- **Edge cases:** PID reuse guarded by `processMatchesExe` — compares
  basename of process exe (`tasklist` CSV on Windows; `/proc/<pid>/exe`
  readlink, fallback `ps -o comm=` on POSIX) normalized (strip `.exe`,
  lowercase) against recorded `exe` (`launcherProcess.js:73–108`). A stale
  record pointing at a reused PID belonging to a different program is
  **not** killed.
- **Verification:** VERIFIED.
- **Test evidence:** `tests/unit/cli-launcher-process.test.js` — record
  round-trip, malformed JSON → null, non-integer PIDs → null, invalid
  serverPid dropped, exe-mismatch guard, port probe helpers.
- **OpenProxy comparison:** **MISMATCH/UNKNOWN** — OpenProxy is a single
  in-process server; no launcher PID file found in `src/cli` listing.
  `server.rs`/`runtime.rs` exist; an endpoint sidecar is written via
  `write_endpoint` (`src/main.rs:476–480`) recording host/port for CLI
  discovery, not PIDs. `openproxy server start --detach` may spawn a
  detached process — `src/cli/server.rs` not fully read → PARTIAL.
- **Rust migration requirements:** if OpenProxy keeps a detach mode, needs
  its own PID/lockfile story; singleton enforcement must be redesigned
  (port bind failure is the natural Rust equivalent).
- **Unresolved questions:** exact contents/format of OpenProxy's endpoint
  sidecar file (`write_endpoint`/`read_endpoint` in `src/cli/server.rs` —
  file unread).

## Behavior `CLI-PROC-02` — `stopPreviousInstance(port)` fast path

- **Description:** On every launcher start:
  1. `setImmediate` → deferred kills: MITM server PID file
     (`<dataDir>/mitm/.mitm.pid`), tunnel PID files
     (`<dataDir>/tunnel/cloudflared.pid`, `tailscale.pid`), and
     `cloudflared` processes whose cmdline contains
     `localhost:<port>` or `127.0.0.1:<port>` (async `exec`, non-blocking).
  2. `stopRecordedInstance(readPidRecord(launcherPidFile))` → kills
     `serverPid` then `cliPid` (order: server first so port frees even if
     CLI kill fails), each guarded by `isPidAlive` + `processMatchesExe`.
  3. `fs.unlinkSync(launcherPidFile)` (best-effort).
  4. `waitForPidsExit(killed, 1000 ms)`.
  5. If `isPortInUse(port)` still true → fallback `killAllAppProcesses()`
     + `killProcessOnPort(port)`.
- **Source:** `cli.js:571–588` (stopPreviousInstance), `cli.js:244–281`
  (tunnel/cloudflared kills), `launcherProcess.js:126–143`
  (stopRecordedInstance), `145–156` (isPortInUse), `171–173`
  (waitForPidsExit).
- **Trigger:** every launcher startup (before `startServer`).
- **Inputs:** target port; PID record file; process table.
- **Processing:** see steps; `isPortInUse` = TCP connect to
  `127.0.0.1:port` with 500 ms timeout (connect→in use; error/timeout→free).
- **Outputs:** killed PIDs; port freed or fallback scan.
- **Side effects:** `taskkill /F /T` (Windows) or `SIGKILL` (POSIX) on
  matched processes; deletes PID files; deletes `launcher.pid`.
- **Dependencies:** OS process tools (`tasklist`, `taskkill`, `ps`,
  `kill`, `netstat`, `lsof`, `powershell` WMI, `sudo -n` for MITM).
- **Error cases:** every kill is best-effort try/catch; scan errors →
  resolve anyway.
- **Edge cases:** `serverPid` null in record → only cliPid candidate;
  self-PID excluded (`pid !== selfPid`); killed list waits only 1 s
  (`PROCESS_EXIT_WAIT_MS`, `cli.js:139`).
- **Verification:** VERIFIED.
- **OpenProxy comparison:** UNKNOWN — no equivalent singleton-kill logic
  found; OpenProxy relies on bind failure presumably. Check
  `src/cli/server.rs`/`runtime.rs` for port-in-use handling → UNKNOWN.
- **Rust migration requirements:** document intended behavior: second
  `openproxy` launch while one runs → error vs. kill-and-takeover? 9router
  **takes over** the port by killing the previous instance. This is a
  significant behavioral choice.
- **Unresolved questions:** does OpenProxy `server start` refuse when port
  busy (likely — `Address already in use` mentioned in main.rs:833 test
  comment) → MISMATCH with 9router takeover semantics.

## Behavior `CLI-PROC-03` — `killAllAppProcesses()` machine-wide scan (fallback)

- **Description:** Full process-table scan for 9router processes:
  - Windows: PowerShell `Get-WmiObject Win32_Process -Filter "Name=\"node.exe\""`
    → CSV of PID+CommandLine; match if cmdline (lowercased) contains `node`
    AND `9router` AND (`cli.js` OR `\9router` OR `/9router`), OR contains
    `next-server`. Excludes own PID.
  - POSIX: `ps aux`; same cmdline heuristic (`node`+`9router`+`cli.js`/`/9router`,
    or `next-server`).
  - Kill: Windows `taskkill /F /PID` (no `/T` here); POSIX `kill -9`.
  - Wait `waitForPidsExit` 1 s.
- **Source:** `cli.js:285–371`.
- **Trigger:** only when port still occupied after PID-record kill
  (`cli.js:585–586`), and on "Update" menu choice (`cli.js:821`).
- **Inputs:** none (scans all processes).
- **Processing:** whitelist heuristic deliberately avoids killing editors/
  grep/cursor that merely mention "9router" (comment 302–303, 328–330).
- **Outputs:** killed PIDs; resolves always (silent fail → resolve).
- **Side effects:** kills `next-server` processes **machine-wide** —
  could kill an unrelated Next.js app's server (named `next-server`) →
  noted risk; heuristic accepted upstream.
- **Dependencies:** `powershell`/`taskkill` (Win), `ps`/`kill` (POSIX).
- **Error cases:** all swallowed.
- **Verification:** VERIFIED.
- **Test evidence:** none directly (scan is exec-based, hard to unit test).
- **OpenProxy comparison:** N/A conceptually (single binary; a Rust port
  would match on its own exe name — safer). MISMATCH by design; document
  that Rust equivalent should NOT kill unrelated `next-server`.
- **Rust migration requirements:** if takeover semantics kept, scope the
  scan to own binary name + data-dir cmdline marker; never match generic
  server names.
- **Unresolved questions:** none.

## Behavior `CLI-PROC-04` — `killProcessOnPort(port)`

- **Description:** Kill whatever listens on the app port:
  - Windows: `netstat -ano | findstr :<port>` → first LISTENING line →
    last token = PID → `taskkill /F /PID`.
  - POSIX: `lsof -ti:<port>` → first PID → `kill -9`.
  - If a PID was killed, `waitForPortFree(port, 3000 ms)`; else resolve.
- **Source:** `cli.js:421–467`; constants `PORT_RELEASE_WAIT_MS=3000`
  (`cli.js:140`).
- **Trigger:** fallback in `stopPreviousInstance`; also on Update choice.
- **Inputs:** port number.
- **Processing:** kills **any** process holding the port — not restricted
  to 9router (could kill an unrelated app if user pointed `--port` at it).
- **Outputs:** port freed (best-effort within 3 s).
- **Side effects:** force-kill arbitrary listener.
- **Error cases:** all swallowed → resolve.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** UNKNOWN (see CLI-PROC-02).
- **Rust migration requirements:** decide guard rails — 9router kills
  unconditionally; Rust port should at least verify the listener is an
  openproxy process before killing (security improvement →
  INTENTIONAL_CHANGE candidate).
- **Unresolved questions:** whether `findstr :<port>` substring match can
  hit unrelated ports (e.g. `:20128` matches `:201280`? — `findstr :20128`
  matches any line containing ":20128", including ":201280"–":201289" —
  edge case VERIFIED by string semantics; impact: could kill wrong PID).
  Mark PARTIAL — `netstat` output PID column parse takes last whitespace
  token which is PID for `netstat -ano` (VERIFIED format knowledge, not
  executed).

## Behavior `CLI-PROC-05` — Tunnel & MITM cleanup (deferred)

- **Description:** On startup, deferred via `setImmediate` (non-blocking):
  - `killProxyByPidFile()`: `<dataDir>/mitm/.mitm.pid` — Windows:
    `taskkill /T` graceful → wait ≤1.5 s → `taskkill /F /T` → PowerShell
    `Stop-Process -Force` last resort; POSIX: `sudo -n kill -TERM` (cached
    sudo) fallback `process.kill SIGTERM` → wait → `sudo -n kill -9`/
    `SIGKILL`. Deletes pid file.
  - `killTunnelByPidFile()`: `<dataDir>/tunnel/cloudflared.pid` and
    `tailscale.pid` via `killByPidFile` (taskkill /F /T or SIGKILL).
  - `killCloudflaredByAppPort(port)`: async scan (`ps`/WMI) for
    `cloudflared` processes whose cmdline contains `localhost:<port>` or
    `127.0.0.1:<port>` → kill.
- **Source:** `cli.js:228–249` (killByPidFile/killTunnelByPidFile),
  `cli.js:253–281` (cloudflared scan), `cli.js:390–418` (MITM),
  `cli.js:575–579` (deferred invocation).
- **Trigger:** every launcher start; also `cleanup()` on shutdown
  (`cli.js:707–710`) — note shutdown calls them synchronously (not
  deferred).
- **Inputs:** pid files; process cmdlines; port.
- **Processing:** MITM gets graceful-then-force escalation because it runs
  privileged and needs to clean host entries (comment 388–389).
- **Outputs:** terminated helper processes; deleted pid files.
- **Side effects:** `sudo -n` attempts; process kills.
- **Error cases:** all best-effort.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** PARTIAL — OpenProxy manages tunnels in-process
  (`TunnelManager`, `src/core/tunnel`, `spawn_boot_resume` at
  `src/main.rs:482–484`) and has `cli/mitm.rs` + `cli/tunnel_rt.rs`.
  Whether it kills stale external tunnel PIDs on startup → UNKNOWN.
- **Rust migration requirements:** port the "kill stale helpers on boot"
  behavior or document divergence; MITM privilege model differs entirely
  in Rust (no Node helper process) — likely INTENTIONAL_CHANGE.
- **Unresolved questions:** where MITM/tunnel PID files are written
  (server-side code, out of this scope) — referenced paths only.

## Behavior `CLI-PROC-06` — `cleanup()` shutdown kill sequence

- **Description:** Idempotent (`isCleaningUp` guard): stop boot spinner;
  `removePidRecordIfOwner` (only if record.cliPid === own pid);
  `killTray()`; `killProxyByPidFile()`; `killTunnelByPidFile()`;
  `process.kill(server.pid, "SIGKILL")`; `process.kill(-server.pid,
  "SIGKILL")` (process group — works because child is `detached:true`).
  All in try/catch; no waiting for exit.
- **Source:** `cli.js:694–718`.
- **Trigger:** SIGINT/SIGTERM/SIGHUP handlers, menu Exit, menu error,
  tray onQuit, hide-to-tray (Win/Linux), update choice.
- **Inputs:** `server` child handle, `launcherPidFile`.
- **Processing:** synchronous best-effort kills; caller then
  `setTimeout(() => process.exit(0), 100)`.
- **Outputs:** terminated child + helpers; process exit 0 (or 1 on error).
- **Side effects:** SIGKILL (no graceful shutdown of the Next server —
  child gets no SIGTERM, only SIGKILL via pid and group).
- **Error cases:** `killTray` require may throw → inner try/catch;
  everything swallowed.
- **Verification:** VERIFIED.
- **Test evidence:** none (signal paths untested upstream).
- **OpenProxy comparison:** MISMATCH — in-process server; `cleanup`
  equivalent is `tokio::select!` shutdown signal (`src/main.rs:541–552`)
  with no child to kill. Whether OpenProxy traps SIGINT for graceful DB
  flush → UNKNOWN.
- **Rust migration requirements:** Rust should implement graceful shutdown
  (axum `with_graceful_shutdown`) — arguably better than 9router's SIGKILL;
  document as INTENTIONAL_CHANGE unless byte-parity required.
- **Unresolved questions:** does the Next server child handle SIGTERM at
  all (it never receives one from cleanup — SIGKILL only)? Server-side
  signal handlers in `custom-server.js`/Next → UNKNOWN, likely none.

## Behavior `CLI-PROC-07` — Wait helpers

- **Description:**
  - `waitServerReady(port,{timeoutMs:15000,intervalMs:150})` — TCP connect
    poll to `127.0.0.1:port` (`cli.js:11–27`).
  - `waitForExit(pid,timeoutMs)` — sync `process.kill(pid,0)` probe every
    100 ms via `Atomics.wait` sleep (`cli.js:373–386`).
  - `waitForPortFree(port,{timeoutMs:3000,intervalMs:50})` /
    `waitForPidsExit(pids,{timeoutMs:3000})` — async poll wrappers
    (`launcherProcess.js:158–173`).
- **Source:** as cited.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** N/A (no child process). `server start` health
  check may exist in `src/cli/server.rs` → UNKNOWN.
- **Unresolved questions:** none.

## Behavior `CLI-PROC-08` — Hide-to-tray process handoff (Win/Linux)

- **Description:** Menu "Hide to Tray" on Windows/Linux spawns
  `node cli.js --tray --skip-update -p <port>` **detached, stdio ignore,
  unref'd**, then `cleanup()` (kills current server child) and
  `process.exit(0)`. The bg process re-runs the whole launcher: self-heal,
  stopPreviousInstance (port now free → fast path), spawnServer fresh,
  tray-only mode. On macOS instead the **same** process keeps running with
  SIGHUP ignored (tray already initialized).
- **Source:** `cli.js:835–877` (hide branch), `cli.js:770–798` (tray mode),
  autostart enable at `cli.js:840–843`.
- **Trigger:** interface menu → "Hide to Tray (Background)".
- **Inputs:** current port; `__filename` (cli.js path).
- **Processing:** new process inherits env; `--skip-update` avoids update
  check; non-TTY + skip-update would auto-tray anyway but `--tray` is
  explicit.
- **Outputs:** new background PID printed; old process exits.
- **Side effects:** brief window where port is killed then re-bound —
  in-flight requests dropped.
- **Error cases:** spawn failure → uncaught? (spawn is sync-ish; errors
  surface via 'error' event — no handler attached → potential unhandled
  'error' event crash; UNKNOWN edge).
- **Verification:** VERIFIED (code read).
- **OpenProxy comparison:** MISMATCH — no tray/background mode.
- **Rust migration requirements:** N/A unless tray feature ported.
- **Unresolved questions:** race between bg process's stopPreviousInstance
  and old process's cleanup kill — bg spawned BEFORE cleanup, so bg's
  PID-record write may be overwritten by old process? Actually old process
  already wrote its record at spawn; bg writes its own after its spawn.
  Ordering: bg starts → self-heal → stopPreviousInstance (sees OLD record,
  kills old cliPid — which is exiting anyway — and old serverPid already
  dead?) — wait, cleanup() kills server AFTER bg spawn; bg's
  stopPreviousInstance may run while old server still alive → bg kills it
  via record (exe match = node) → then bg spawns new server on same port.
  Then old process cleanup() also kills "server.pid" — its own child,
  already dead. Net effect works but ordering is subtle → PARTIAL
  confidence on race-freedom; mark edge case UNKNOWN.
