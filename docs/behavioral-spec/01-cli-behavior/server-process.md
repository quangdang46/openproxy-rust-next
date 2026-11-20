# Server Process — Spawn, Restart & `custom-server.js` Wrapper

Primary sources:
- `reference/9router/cli/cli.js` lines 552–945 (`spawnServer`, `attachServerEvents`,
  `tryRestart`, `startServer`)
- `reference/9router/custom-server.js` (139 lines, full)
- `reference/9router/next.config.mjs` (full)
- `reference/9router/src/instrumentation.js`, `src/dashboardGuard.js` (partial)

## Behavior `CLI-SRV-01` — Server entry resolution

- **Description:** The launcher looks for `cli/app/custom-server.js`; if
  absent falls back to `cli/app/server.js`. The chosen path is spawned as
  `node --max-old-space-size=6144 <serverPath>` with `cwd = cli/app`.
- **Source:** `cli.js:552–558` (`standaloneDir`, `customServerPath`,
  `serverPath`), `cli.js:666–676` (spawn args/cwd).
- **Trigger:** every `spawnServer()`.
- **Processing:** `custom-server.js` is preferred because it "injects real
  socket IP" (comment `cli.js:552–553`). In `custom-server.js`,
  `require.main === module` → requires `./server.js` if present, else
  rewrites `process.argv` to `next start` and requires the Next bin
  (`custom-server.js:128–139`).
- **Outputs:** HTTP(S?) server on `PORT`/`HOSTNAME` env.
- **Error cases:** neither file exists → launcher exits 1 before spawn
  (`cli.js:560–564`).
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH-by-design — OpenProxy binds
  `TcpListener` in-process (`src/main.rs:464`); no child, no custom-server
  wrapper. `custom-server.js`'s functions (below) must be re-homed into
  Rust middleware/kernel — see CLI-SRV-04/05.
- **Unresolved questions:** whether `cli/app/custom-server.js` in the
  published package is byte-identical to repo `custom-server.js` —
  `build-cli.js` copies standalone output; PARTIAL.

## Behavior `CLI-SRV-02` — Child spawn contract

- **Description:** `spawn(RUNTIME, ["--max-old-space-size=6144",
  serverPath], {cwd: standaloneDir, stdio, detached: true, windowsHide:
  true, env})` where `RUNTIME = process.execPath` (absolute node path),
  env = `{...buildEnvWithRuntime(process.env), PORT: String(port),
  HOSTNAME: host}`.
- **Source:** `cli.js:207` (RUNTIME), `cli.js:663–676`.
- **Trigger:** `spawnServer()` initial + every restart.
- **Inputs:** resolved port/host; full launcher env.
- **Outputs:** `child.pid` recorded in `launcher.pid` (`cli.js:686`).
- **Side effects:** `detached:true` → child is process-group leader
  (POSIX) enabling `kill(-pid)`; on Windows `windowsHide` hides console.
  `PORT`/`HOSTNAME` are the ONLY app-config env the launcher sets —
  everything else (DATA_DIR, JWT_SECRET, proxies…) must come from user
  env / `.env` loaded by Next.
- **Error cases:** `server.on("error")` → `tryRestart` (CLI-SRV-03);
  `server.on("close", code)` → restart unless clean/shutting down.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** PARTIAL — OpenProxy reads `PORT`/`HOSTNAME`
  via clap env (`src/cli/mod.rs:92–96`) in-process; no spawn. Heap flag
  `--max-old-space-size=6144` irrelevant in Rust.
- **Unresolved questions:** does the standalone Next server read `.env`
  from `cli/app` cwd or DATA_DIR? Next.js loads `.env*` from project dir
  (= `cli/app`) — but packaged app likely has none; env contract is
  therefore "export vars before `9router`". PARTIAL — not verified against
  Next standalone dotenv behavior.

## Behavior `CLI-SRV-03` — Crash detection & restart policy

- **Description:**
  - `server.on("error")` → log "Failed to start server: <msg>" →
    `tryRestart()` (or cleanup+exit 1 if shutting down).
  - `server.on("close", code)` → if `isShuttingDown || code===0` →
    `process.exit(code||0)`; else `tryRestart(code)`.
  - `tryRestart`: if alive ≥30 s (`RESTART_RESET_MS`) reset counter;
    if `restartCount >= MAX_RESTARTS (2)` → log "crashed 2 times",
    attempt to set `mitmEnabled=false` in legacy `db.json`
    (`<dataDir>/db.json` — note: **legacy path**, current DB is SQLite —
    likely dead code, PARTIAL), reset counter, respawn immediately;
    else `restartCount++`, delay = `min(1000*count, 10000)` ms, print
    crash log (last 50 stderr lines ring buffer) when `--log` off,
    respawn after delay.
- **Source:** `cli.js:643–644` (constants), `cli.js:660–661,677–683`
  (crashLog), `cli.js:892–942` (attachServerEvents/tryRestart).
- **Trigger:** child 'error'/'close' events.
- **Inputs:** exit code/signal; `crashLog` ring buffer (50 lines, only
  populated when `!showLog`).
- **Outputs:** console error lines; respawned child (new PID record).
- **Side effects:** writes `mitmEnabled=false` to db.json on repeated
  crashes; repeated spawn/kill cycles.
- **Error cases:** spawn itself throwing synchronously is NOT handled
  (only async 'error' event) — edge UNKNOWN.
- **Edge cases:** exit code 0 → launcher exits 0 (no restart) — a clean
  server shutdown kills the whole CLI; non-zero → restart up to policy.
  Restart counter is per `startServer` invocation (menu loop does not
  reset it).
- **Verification:** VERIFIED.
- **Test evidence:** none found for restart logic (UNKNOWN).
- **OpenProxy comparison:** MISMATCH — in-process axum server; a panic in
  a request handler doesn't kill the process (tokio task), and there's no
  supervisor restart loop. If OpenProxy wants 9router semantics it would
  need an external watchdog — likely INTENTIONAL_CHANGE (Rust process is
  far more stable; restart loop was for Node crashes).
- **Rust migration requirements:** document divergence; optionally keep
  "exit code propagates" behavior (main.rs returns Result → non-zero on
  error).
- **Unresolved questions:** whether db.json write targets a stale path
  (ARCHITECTURE.md says state moved to SQLite `db/data.sqlite`; the
  crash-handler still writes `db.json` → probable dead code → PARTIAL).

## Behavior `CLI-SRV-04` — `custom-server.js` request sanitization

- **Description:** Wraps `http.createServer`: for every request derives
  client IP from `req.socket.remoteAddress` (unspoofable), strips
  client-supplied `x-forwarded-for`, `x-real-ip`, `x-9r-via-proxy`,
  `x-9r-peer-token`; sets `x-9r-real-ip` = proxyIp only when socket peer
  is loopback AND forwarding headers present, else socket IP; sets
  `x-9r-peer-token` = per-process random `PEER_TOKEN` (also exported as
  env `NINEROUTER_PEER_TOKEN`) proving the header was stamped locally;
  sets `x-9r-via-proxy=1` when forwarding headers existed.
- **Source:** `custom-server.js:9–14` (PEER_TOKEN), `52–78` (wrapper).
- **Trigger:** every HTTP request to the server.
- **Inputs:** raw socket + headers.
- **Processing:** see description; `isLoopbackProxy` checks
  `127.0.0.1`, `::1`, `::ffff:127.0.0.1` (line 61).
- **Outputs:** mutated `req.headers` passed to Next handler.
- **Side effects:** env var `NINEROUTER_PEER_TOKEN` set at module load;
  `process.env` mutation visible to all downstream code.
- **Dependencies:** none.
- **Error cases:** none (pure header logic).
- **Verification:** VERIFIED.
- **OpenProxy comparison:** PARTIAL — OpenProxy has
  `src/core/h2c.rs` (h2c handling exists) and trusted-peer logic
  presumably in `src/server`/`src/core/auth`; whether it stamps an
  equivalent unspoofable peer-IP header + peer token → UNKNOWN (needs
  `src/server` middleware audit). `src/lib/auth/trustedPeer.js` on the
  9router side consumes these headers (dashboardGuard `hasTrustedPeerHeaders`).
- **Rust migration requirements:** MUST port — this is the anti-IP-spoofing
  boundary for rate limiting and localhost-only routes. Highest-priority
  security item in this spec area.
- **Unresolved questions:** exact header names OpenProxy uses; whether
  OpenProxy ConnectInfo (`into_make_service_with_connect_info::<
  SocketAddr>()`, main.rs:545) already provides real peer IP to handlers
  (likely yes — axum ConnectInfo is the idiomatic equivalent → PARTIAL).

## Behavior `CLI-SRV-05` — `custom-server.js` h2c downgrade

- **Description:** Intercepts server `'upgrade'` events for `h2c` (HTTP/2
  cleartext prior-knowledge, sent by "JBR 25" clients): validates
  `content-length` (safe int ≥0 else destroy socket), buffers the upgrade
  head + body until `content-length` bytes received, then **replays** the
  request through the wrapped HTTP/1.1 handler via a synthetic
  `http.IncomingMessage`/`ServerResponse` with `shouldKeepAlive=false`,
  `connection: close`; strips `upgrade`/`http2-settings` headers.
- **Source:** `custom-server.js:79–124`.
- **Trigger:** `Upgrade: h2c` requests (JetBrains Runtime clients).
- **Inputs:** socket, head buffer, content-length.
- **Processing:** see description; body accumulation capped by declared
  content-length; on complete → `serve()` replay.
- **Outputs:** normal HTTP/1.1 response over the upgraded socket.
- **Side effects:** socket lifecycle managed manually; errors →
  `console.error("Failed to downgrade h2c request")` + destroy.
- **Error cases:** invalid content-length → `socket.destroy()`; handler
  throw → logged + destroy.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** PARTIAL — `src/core/h2c.rs` exists (named in
  module listing). Whether it implements the same JBR-25 replay semantics
  → UNKNOWN (file unread). axum/hyper may handle h2c differently
  (hyper supports h2c prior knowledge natively in some configs).
- **Rust migration requirements:** audit `src/core/h2c.rs` against this
  spec; likely already covered (file exists specifically for this).
- **Unresolved questions:** which clients still need this in 2026; whether
  hyper's h2c support makes the shim unnecessary.

## Behavior `CLI-SRV-06` — Background token refresh kick-off

- **Description:** On server `'listening'` (first time only,
  `backgroundRefreshStarted` guard), dynamically imports
  `src/sse/services/backgroundTokenRefresh.js` (source path — absent in
  published standalone, where app bootstrap covers it) and calls
  `startBackgroundTokenRefresh()`; registers `process.once` SIGINT/SIGTERM
  → `stopBackgroundTokenRefresh()`. Import failure is silent unless
  `DEBUG_BACKGROUND_TOKEN_REFRESH` env set.
- **Source:** `custom-server.js:16–47`, hook at `76–78`.
- **Trigger:** first `listening` event.
- **Inputs:** none.
- **Side effects:** starts periodic OAuth token refresh scheduler;
  signal handlers (note: `once` — first SIGINT consumed here AND by
  launcher's own handler; both fire since `once` per-process — actually
  this registers on the **server child** process, launcher's handlers are
  on the parent — no conflict).
- **Error cases:** import/start failure → console.error, fail-open.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** PORTED — `openproxy::oauth::background_refresh::
  spawn_background_token_refresh` (`src/main.rs:450–453`, comment cites
  9router `backgroundTokenRefresh.js`). PARTIAL — verify tick interval/
  lead-time parity (comment says 5 min tick, 30 min lead).
- **Unresolved questions:** none significant.

## Behavior `CLI-SRV-07` — Next.js instrumentation hook

- **Description:** `src/instrumentation.js` `register()` runs on
  `NEXT_RUNTIME === "nodejs"`: installs console-log capture
  (`initConsoleLogCapture` — buffers console output for dashboard
  observability), installs catalog source override, starts model catalog
  sync.
- **Source:** `src/instrumentation.js` (full file, 20 lines).
- **Trigger:** Next.js server startup (both dev and standalone).
- **Verification:** VERIFIED.
- **OpenProxy comparison:** PARTIAL — `console_logs` module +
  `ConsoleLogMakeWriter` exist (`src/main.rs:16,404–413`); catalog sync
  exists (`catalog_overlay::spawn_model_catalog_sync`, main.rs:455–459,
  `MODEL_CATALOG_SYNC=off` disable). Likely ported — PARTIAL pending parity.
- **Unresolved questions:** exact env parity for catalog sync disable
  (`MODEL_CATALOG_SYNC` honored in OpenProxy per comment — VERIFIED in
  comment only).

## Behavior `CLI-SRV-08` — `next.config.mjs` runtime-relevant config

- **Description:** `output: "standalone"`; `distDir` from
  `NEXT_DIST_DIR` (default `.next`); `serverExternalPackages` keeps
  `better-sqlite3, sql.js, node:sqlite, bun:sqlite, open,
  @aws-sdk/credential-providers, wreq-js, undici` external (each with a
  comment explaining bundling breakage); `proxyClientMaxBodySize` default
  `128mb` via `NINEROUTER_PROXY_CLIENT_MAX_BODY_SIZE`; rewrites map
  `/v1/*`→`/api/v1/*`, `/v1beta`, `/codex/*`→`/api/v1/responses`,
  `/responses`, `/systemone`.
- **Source:** `next.config.mjs` (full file read).
- **Trigger:** `next build` (CLI package build) and `next start`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH-by-design — no Next.js; equivalent
  concerns are axum body limits, route mounts, TLS client impersonation
  (`wreq` dep in Cargo.toml serves the `wreq-js` role). Route rewrite
  table → OpenProxy route registration (audit `src/server`).
- **Unresolved questions:** OpenProxy max body size default — UNKNOWN.

## Behavior `CLI-SRV-09` — Port/host resolution & display

- **Description:** Launcher defaults `port=20128`, `host="0.0.0.0"`.
  `getDisplayHost()` returns `"localhost"` when host is `0.0.0.0` (for
  display only). When bound to `0.0.0.0`, prints yellow warning with first
  non-internal IPv4 (`getLanIp`). Dashboard URL shown as
  `http://<displayHost>:<port>/dashboard`; endpoint resolution for menus
  prefers tunnel public URL (`utils/endpoint.js` → `GET /api/tunnel/status`).
- **Source:** `cli.js:119–135` (constants, getLanIp, getDisplayHost),
  `cli.js:649–655` (warning + url), `cli.js:608–615` (menu subtitle),
  `utils/endpoint.js:13–20`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH — defaults `127.0.0.1:4623`
  (`src/cli/mod.rs:92–96`), warns in flag help to pair `0.0.0.0` with
  strong `INITIAL_PASSWORD` (lines 80–91). INTENTIONAL_CHANGE likely
  (safer default) — confirm.
- **Unresolved questions:** none.
