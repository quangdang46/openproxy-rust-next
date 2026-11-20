# OpenProxy (Rust) Comparison — CLI & Runtime

Scope: `reference/openproxy` @ `0cc228248090350a37ebafbd33d25b46e9590bd9`.
Files actually read: `Cargo.toml`, `src/main.rs` (full), `src/cli/mod.rs`
(lines 1–340 of 2226), `src/cli/config.rs` (grep), `src/cli/connect.rs`
(head + grep), `src/cli/connect_tools.rs` (grep), `src/cli/` directory
listing. Deeper files (`server.rs`, `runtime.rs`, `doctor.rs`, `auth.rs`,
`server/api/*`, `core/auth`, `core/h2c.rs`) NOT read → marked UNKNOWN.

## Architectural divergence (by design)

| Aspect | 9Router | OpenProxy |
|---|---|---|
| Process model | Launcher CLI + detached Node child running Next standalone | Single Rust binary; server in-process (`#[tokio::main]`, axum) |
| Default bind | `0.0.0.0:20128` | `127.0.0.1:4623` (`HOSTNAME`/`PORT` env, `HOST` legacy alias promoted in main.rs:26–33) |
| CLI parsing | Hand-rolled argv scan; unknown args silently ignored | clap derive; strict; global flags + ~26 subcommands |
| Interactive UI | Interface menu + Terminal UI (enquirer) + system tray | None found — headless CLI + optional browser open |
| Autostart | launchd/VBS/.desktop via tray menu | None found (`server start --detach` is closest) |
| Singleton | PID file + exe-guard + port kill takeover | UNKNOWN — likely bind-failure error |
| Crash recovery | Restart loop (max 2, backoff, crash-log dump) | N/A in-process |
| Runtime deps | npm self-heal into `<dataDir>/runtime` | Compiled-in |
| Config | `DATA_DIR` env only; settings in SQLite | `--data-dir` flag + `DATA_DIR`/`OPENPROXY_DATA_DIR` env + `~/.config/openproxy/config.toml` profiles |
| Versioning | cli/package.json semver + npm registry check | `OPENPROXY_VERSION` via build.rs (tag→git→cargo) |
| Update | Advisory npm install command | `update-openproxy.sh` script (out-of-band) |

## Feature parity matrix (CLI surface)

| 9Router command/feature | OpenProxy equivalent | Status |
|---|---|---|
| `9router` (start server + menu) | bare `openproxy` / `openproxy server start` | PARTIAL — server starts, no menu/tray |
| `--port/-p`, `--host/-H` | `--port`, `--host` (env PORT/HOSTNAME) | VERIFIED flags exist; defaults differ |
| `--no-browser` | `--no-open`/`OPENPROXY_NO_OPEN` + auto-open on TTY | PARTIAL (9router flag is dead code anyway) |
| `--log` | `-v`/`-vv`/`RUST_LOG` | PARTIAL |
| `--skip-update`, `--tray` | none | MISMATCH (no update check/tray) |
| `--help`, `--version` | clap `--help`, `--version` | VERIFIED |
| `connect <url>` | `openproxy connect` (`cli/connect.rs`) | PARTIAL — ported, audit details |
| `show [tools]` | `openproxy show` (`cli_connect::run_show`) | PARTIAL — ported |
| `xai video` | none found (`media` cmd may cover — UNKNOWN) | MISMATCH/UNKNOWN |
| Interface menu / Terminal UI | none | MISMATCH |
| Tray + autostart | none | MISMATCH |
| `POST /api/shutdown` + SHUTDOWN_SECRET | `shutdown_signal` in main.rs:541–552 | PARTIAL — mechanism ported; route/auth unverified |

## Security-relevant parity items (priority for round 2)

1. **Peer-IP sanitization** — 9router `custom-server.js` stamps
   `x-9r-real-ip`/`x-9r-peer-token`/`x-9r-via-proxy` from the TCP socket.
   OpenProxy uses axum `ConnectInfo<SocketAddr>` (main.rs:545) — likely
   equivalent, but middleware consumption unaudited → UNKNOWN, HIGH
   priority (rate-limit/IP-spoof boundary).
2. **JWT/session bootstrap** — 9router `jwt-secret` file + `INITIAL_
   PASSWORD`/`123456` + remote default-password lockout. OpenProxy
   generates a one-time password printed at startup (main.rs:502–514) —
   INTENTIONAL_CHANGE likely; verify no weaker path.
3. **`x-9r-cli-token` local admin auth** — 9router machine-id+secret
   HMAC-ish token for TUI→localhost API. OpenProxy CLI uses direct DB +
   `OPENPROXY_API_KEY` — different trust model → document.
4. **h2c downgrade shim** — `custom-server.js:79–124` for JBR-25 clients;
   `src/core/h2c.rs` exists → audit parity.
5. **Body size limit** — 9router `128mb` via `NINEROUTER_PROXY_CLIENT_
   MAX_BODY_SIZE`; OpenProxy axum default (`DefaultBodyLimit`) —
   UNKNOWN, verify `/v1` large-payload handling.
6. **Loopback-only routes** — 9router `LOCAL_ONLY_PATHS` in
   dashboardGuard; OpenProxy equivalent middleware — UNKNOWN.

## Items confirmed N/A for Rust (no port needed)

- npm runtime self-heal (sql.js/better-sqlite3/systray2) — native deps.
- `NODE_PATH` injection — compiled-in.
- Process-group SIGKILL cleanup — in-process shutdown instead.
- npm-registry update check — different release channel.

## Items needing owner decision (divergences)

- Default bind `0.0.0.0` → OpenProxy `127.0.0.1` (safer; likely
  INTENTIONAL_CHANGE — confirm).
- Port `20128` → `4623`.
- No interactive menu/tray — desktop UX dropped or deferred?
- Kill-and-takeover singleton vs bind-error.
- `xai video` CLI command — port or drop?
- `db.json` legacy crash-handler write — dead code upstream; ignore.

## Round-2 checklist for this area

- [ ] Read `reference/openproxy/src/cli/server.rs` + `runtime.rs`
      (detach mode, endpoint sidecar, port-conflict behavior).
- [ ] Grep openproxy for `tokio::signal|ctrl_c|shutdown_signal|
      with_graceful_shutdown` (signal handling).
- [ ] Audit `src/server` middleware for peer-IP/ConnectInfo usage,
      loopback-only routes, `/api/shutdown` route + SHUTDOWN_SECRET.
- [ ] Check `src/core/h2c.rs` vs custom-server.js h2c replay.
- [ ] Diff `connect.rs`/`connect_tools.rs` vs 9router connect.js/
      connectTools.js (flags, file modes, exit codes, saved creds).
- [ ] Check `media.rs` for video-generation coverage (xai video parity).
- [ ] Read `docs/parity-9router*.md` in openproxy for already-decided
      divergences.
- [ ] Grep openproxy env usage for `JWT_SECRET|API_KEY_SECRET|
      MACHINE_ID_SALT|INITIAL_PASSWORD|ENABLE_REQUEST_LOGS|
      OBSERVABILITY_*|HTTP_PROXY`.
- [ ] Verify OpenProxy body-size limit config vs 128mb.
- [ ] Check `dashboardGuard.js` tail (lines ~200–363) for cli-token
      acceptance scope and PUBLIC/LOCAL_ONLY enforcement details.
