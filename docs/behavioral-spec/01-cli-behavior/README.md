# 01 — CLI & Runtime Behavior (9Router)

Behavioral specification of the 9Router CLI launcher and process lifecycle,
reverse-engineered from the pinned reference clone.

- **Reference repo:** `reference/9router` @ `1855aa44473e88feac9d3f131b9c0c5fc9706b68`
- **Comparison repo:** `reference/openproxy` @ `0cc228248090350a37ebafbd33d25b46e9590bd9`
- **Scope:** CLI package (`cli/`), server bootstrap (`custom-server.js`,
  `next.config.mjs`, `src/instrumentation.js`, `src/lib/dataDir.js`,
  `src/dashboardGuard.js`, `src/app/api/shutdown/route.js`, `src/lib/auth/*`,
  `src/lib/db/paths.js`, `src/shared/utils/machineId.js`,
  `src/lib/usageDb.js` shim, `src/sse/utils/logger.js`), packaging
  (`cli/scripts/build-cli.js`, `Dockerfile`, `start.sh`).
- **Out of scope:** HTTP route behavior under `src/app/api/v1*` (covered by
  other spec areas), provider executors, dashboard UI internals.

## Architecture summary (verified by reading source)

9Router ships **two artifacts in one repo** (see `reference/9router/CLAUDE.md`):

1. **Dashboard + gateway** — root `package.json` (`9router-app`, Next.js 16,
   `output: "standalone"`). Serves `/dashboard` UI and `/v1/*` API. Started via
   `custom-server.js` (wraps `http.createServer` to sanitize forwarding
   headers, handles h2c→HTTP/1.1 downgrade, starts background token refresh on
   `listening`).
2. **CLI launcher** — `cli/` package, published to npm as `9router` with
   `bin: { "9router": "./cli.js" }`. `cli.js` is a CommonJS Node script that:
   - parses flags/subcommands,
   - self-heals runtime deps into `~/.9router/runtime` (SQLite engines, systray),
   - kills any previous instance (PID-record fast path → process scan fallback),
   - spawns the bundled standalone server (`cli/app/custom-server.js` or
     `cli/app/server.js`) as a **detached child** with `PORT`/`HOSTNAME` env,
   - polls TCP readiness, then runs an interactive interface menu loop
     (Web UI / Terminal UI / Hide-to-tray / Exit) or tray-only mode.

## File index

| File | Contents |
|------|----------|
| [cli-overview.md](cli-overview.md) | Package structure, bin entry, packaging/build, subcommand dispatch order |
| [cli-arguments.md](cli-arguments.md) | Flags, subcommands (`connect`, `show`, `xai video`), help/version output, exit codes |
| [startup-lifecycle.md](startup-lifecycle.md) | Full launch sequence: arg parse → runtime self-heal → previous-instance stop → spawn → readiness → menu loop |
| [process-management.md](process-management.md) | PID record file, `stopPreviousInstance`, `killAllAppProcesses`, `killProcessOnPort`, tunnel/MITM cleanup, PID-reuse guard |
| [server-process.md](server-process.md) | Detached child spawn env/stdio, crash-restart policy, `custom-server.js` wrapper behavior, port/host resolution |
| [shutdown-signals.md](shutdown-signals.md) | SIGINT/SIGTERM/SIGHUP handling, cleanup order, tray quit, HTTP `/api/shutdown`, `SHUTDOWN_SECRET` |
| [tray-autostart.md](tray-autostart.md) | System tray (Windows PowerShell NotifyIcon, macOS/Linux systray2), autostart (launchd/VBS/.desktop), hide-to-tray flow |
| [configuration.md](configuration.md) | Data directory resolution (`DATA_DIR`), settings/password storage, machine-id + CLI token auth, runtime deps dir |
| [environment-variables.md](environment-variables.md) | Full env-var inventory consumed by CLI + server bootstrap |
| [logging-diagnostics.md](logging-diagnostics.md) | Console log capture, `usage.json`/`log.txt`, `LOG_LEVEL`, `ENABLE_REQUEST_LOGS`, crash-log ring buffer, `--log` flag |
| [openproxy-comparison.md](openproxy-comparison.md) | Side-by-side: what OpenProxy (Rust) already implements vs 9Router gaps |

## Conventions used in this spec

- **Behavior ID** format: `CLI-<AREA>-<NN>` (e.g. `CLI-ARG-01`).
- Every entry cites `repo + file path + symbol + line range` actually read.
- Verification status per `AGENTS.md`: `VERIFIED` / `PARTIAL` / `UNKNOWN` /
  `MISMATCH` / `INTENTIONAL_CHANGE` / `RUST_PASS`.
- "OpenProxy comparison" marks the Rust reference's equivalent or
  `UNKNOWN`/`MISMATCH` where no equivalent exists.

## Cross-cutting test evidence (9Router)

Located in `reference/9router/tests/` (vitest, **not** wired into root
`npm test` — run `cd tests && npm install && npx vitest run`):

- `tests/unit/cli-launcher-process.test.js` — PID record round-trip,
  malformed-record rejection, PID-reuse exe guard, port probes.
- `tests/unit/cli-connect.test.js` — `connect` arg parsing, URL normalization,
  cookie extraction, per-tool config writers.
- `tests/unit/cli-show.test.js` — `show` offline read, key masking.
- `tests/unit/cli-xai-video.test.js` — `xai video` full flow against a local
  stub HTTP server.
- `tests/unit/cli-build-artifacts.test.js` — `build-cli.js` artifact copying.

Known-fail note (from `reference/9router/CLAUDE.md`): the suite is not expected
to be all-green on a plain checkout; ~26 catalogued known fails +
`embeddings.cloud.test.js` (missing `cloud/` dir) + `xai-oauth-service` timeout.
None of the CLI tests above are in `tests/__baseline__/known-fails.txt` as far
as inspected (PARTIAL — list not exhaustively diffed).

## Key risks for the Rust migration

1. **Process model is launcher+child**, not a single process: the CLI owns a
   detached `node custom-server.js` child, restarts it on crash (max 2, 30 s
   stability reset), and kills it on exit. Rust must decide: in-process server
   (OpenProxy already does this) vs. preserved launcher/child split.
2. **Singleton enforcement** relies on PID file + port scan + process-name
   heuristics — heavily platform-specific (`taskkill`, `netstat`, WMI/`ps`,
   `lsof`).
3. **Runtime self-heal downloads npm packages at runtime** (`better-sqlite3`,
   `sql.js`, `systray2`) into the data dir — irrelevant in Rust (native deps
   are compiled in), but the *data-dir layout* must stay compatible.
4. **Tray + autostart** are OS-integration heavy (launchd plist, Windows VBS,
   freedesktop `.desktop`, PowerShell NotifyIcon, Go systray binary).
5. **Auth bootstrap**: JWT secret file, default password `123456`,
   `INITIAL_PASSWORD` remote-lockout rule, `x-9r-cli-token` machine-id auth.
   See `configuration.md`.
6. **`custom-server.js` request sanitization** (XFF stripping, h2c downgrade,
   peer token) is security-critical and must be ported — OpenProxy has
   `src/core/h2c.rs` already (partial parity, needs audit).

## Unresolved questions (global)

- Does the published `9router` npm package differ from the repo `cli/` source
  at the pinned commit? (`cli/scripts/build-cli.js` bundles `cli/app` from a
  Next standalone build — the *server* artifact may differ from repo source.)
  → PARTIAL; `cli-build-artifacts.test.js` covers copy logic, not content parity.
- Exact behavior of `next dev` vs `next start` paths is out of scope; the CLI
  only ever spawns the standalone build.
- Whether `x-9r-cli-token` middleware path (`src/dashboardGuard.js` remainder,
  lines ~200-363 truncated in my read) has additional bypasses — PARTIAL.
- `src/app/api/version/update` + `src/lib/appUpdater.js` implement an in-app
  updater distinct from the CLI's "print npm install command" flow — needs a
  separate spec area (dashboard/API), flagged here as dependency.
- OpenProxy `docs/parity-9router*.md` files exist and may already document
  intended divergences — not yet cross-checked (UNKNOWN).

## Status legend for this folder

All entries below are `VERIFIED` against the pinned source unless marked
otherwise. OpenProxy comparisons cite `reference/openproxy` files actually
read (`src/main.rs`, `src/cli/mod.rs`, `src/cli/config.rs`,
`src/cli/connect.rs`, `src/cli/connect_tools.rs`, `src/cli/server.rs` —
only partially read; deeper parity requires follow-up).

*Round 1/2 research completed by reading source; no code modified.*
*Round 2/2 should: verify OpenProxy `server.rs`/`runtime.rs` shutdown details,
check `docs/parity-9router*.md`, and audit `dashboardGuard.js` tail + updater.*
