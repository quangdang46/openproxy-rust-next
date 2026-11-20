# Environment Variables — 9Router CLI & Runtime

Sources: `.env.example` (full), `cli/cli.js`, `cli/hooks/*.js`,
`src/lib/dataDir.js`, `src/lib/auth/dashboardSession.js`,
`src/app/api/auth/login/route.js`, `src/shared/utils/{apiKey,machineId}.js`,
`src/instrumentation.js`, `src/sse/utils/logger.js`,
`next.config.mjs`, `src/dashboardGuard.js`, `src/app/api/shutdown/route.js`,
repo-wide `process.env` grep (partial).

## Behavior `CLI-ENV-01` — CLI-consumed variables

| Variable | Consumer | Effect | Source |
|---|---|---|---|
| `DATA_DIR` | dataDir.js, sqliteRuntime.js, client.js, connect.js | data dir override (see CLI-CFG-01) | cited files |
| `APPDATA` | dataDir.js, autostart.js, cli.js getAppDataDir | Windows data dir / Startup folder | dataDir.js:5, autostart.js:101,240 |
| `HOME` | various path fallbacks | POSIX home | grep hits |
| `TRAY_MODE` | set by `--tray` (cli.js:169,203); read once in src/lib (unidentified) | marks tray process | cli.js; PARTIAL reader |
| `NINE_ROUTER_PASSWORD` | connect.js:54 | connect password | connect.js |
| `NINE_ROUTER_API_KEY` | xaiVideo.js:57 | video API key | xaiVideo.js |
| `NINEROUTER_CLI_APP_DIR` | build-cli.js:22 | build-time app dir override | build-cli.js |
| `npm_command` | postinstall.js:8 | `exec` → skip warm-up | postinstall.js |
| `CODESPACES`, `GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN` | cli.js:471–476 | restricted-env detection (dead code?) | cli.js |
| `DISPLAY` | tray.js:37, autostart.js:51 | linux GUI check | tray.js, autostart.js |
| `NODE_ENV` | shutdown route (production block), dashboardGuard dev fallback, Next.js | env mode | route.js:5, dashboardGuard |
| `PORT`, `HOSTNAME` | set BY launcher for child (cli.js:673–674); read by Next | bind addr | cli.js, next runtime |
| `NEXT_PUBLIC_BASE_URL`, `NEXT_PUBLIC_CLOUD_URL` | cloud sync URLing | dashboard/cloud URLs | .env.example, ARCHITECTURE.md |
| `BASE_URL`, `CLOUD_URL` | server-side sync | same, server-preferring | .env.example |
| `NEXT_DIST_DIR` | next.config.mjs | dist dir override | next.config.mjs |
| `NEXT_TRACING_ROOT_MODE` | next.config.mjs | workspace vs project tracing root | next.config.mjs |
| `NINEROUTER_PROXY_CLIENT_MAX_BODY_SIZE` | next.config.mjs | body size, default `128mb` | next.config.mjs |
| `NODE_PATH` | injected into child env by buildEnvWithRuntime | module resolution for sql.js/better-sqlite3 | sqliteRuntime.js:166–172 |
| `SHUTDOWN_SECRET` | api/shutdown route | bearer for dev shutdown | route.js:9 |
| `DEBUG_BACKGROUND_TOKEN_REFRESH` | custom-server.js:43 | verbose import-failure log | custom-server.js |
| `LOG_LEVEL` | sse/utils/logger.js:10 | debug/info/warn/error threshold, default INFO | logger.js |
| `ENABLE_REQUEST_LOGS` | request logging (per ARCHITECTURE.md; consumer file not pinned) | deep request/translation logs under `logs/` | ARCHITECTURE.md:520,538; consumer UNKNOWN |
| `OBSERVABILITY_ENABLED`, `OBSERVABILITY_MAX_RECORDS`, `OBSERVABILITY_MAX_JSON_SIZE`, `OBSERVABILITY_FLUSH_INTERVAL_MS`, `OBSERVABILITY_BATCH_SIZE` | observability subsystem | log buffer tuning | grep hits (files unread → PARTIAL) |
| `JWT_SECRET` | dashboardSession.js:13 | session signing (else jwt-secret file) | dashboardSession.js |
| `INITIAL_PASSWORD` | login route.js:58, dashboardSession.js:82 | default password override | cited |
| `AUTH_COOKIE_SECURE` | dashboardSession.js:27 | force Secure cookie | dashboardSession.js |
| `API_KEY_SECRET` | shared/utils/apiKey.js:3 | API key HMAC secret, default `endpoint-proxy-api-key-secret` | apiKey.js |
| `MACHINE_ID_SALT` | machineId.js:50 | machine-id hash salt, default `endpoint-proxy-salt` | machineId.js |
| `REQUIRE_API_KEY` | .env.example "recommended"; for 9router grep shows it only in .env.example → documented but possibly unused → PARTIAL/UNKNOWN |
| `HTTP_PROXY`,`HTTPS_PROXY`,`ALL_PROXY`,`NO_PROXY` + lowercase | upstream provider calls via `open-sse/utils/proxyFetch.js` | outbound proxy | .env.example, ARCHITECTURE.md:155 |
| `SEARXNG_URL` | built-in web-search provider | search endpoint | .env.example |
| `MODEL_CATALOG_SYNC` | model catalog sync toggle | disable sync | grep hit (file unread) |
| `KIMI_OAUTH_CLIENT_ID`, `KIMI_CODING_OAUTH_CLIENT_ID` | kimi oauth | client ids | grep |
| `TUNNEL_WORKER_URL`, `TUNNEL_TRANSPORT_PROTOCOL`, `CLOUDFLARED_PROTOCOL` | tunnel providers | tunnel config | grep |
| `TRUST_PROXY` | grep hit (file unread) | proxy trust | UNKNOWN |
| `HEADROOM_URL` | headroom feature | headroom endpoint | grep |
| `MIMO_PLATFORM_URL` | xiaomi-mimo | platform url | grep |
| `NINE_ROUTER_PROXY_MANAGED`, `NINE_ROUTER_PROXY_URL`, `NINE_ROUTER_NO_PROXY` | src/lib (proxy pool mgmt) | managed proxy | grep (files unread) |
| `UPDATER_*` (SCRIPT_PATH, WAIT_MIN/MAX_MS, WAIT_CHECK_MS, TAIL_LINES, RETRY_DELAY_MS, RETRIES, RELAUNCH, RELAUNCH_CMD, RELAUNCH_ARGS, PORT, PKG_NAME, LINGER_MS, APP_PORT) | `src/lib/updater/*`, `src/lib/appUpdater.js` | in-app updater (dashboard/API feature) | grep — separate spec area |
| `INSTANCE_NAME` | .env.example "currently unused" | — | .env.example |

## Behavior `CLI-ENV-02` — Env passthrough to server child

- **Description:** Launcher passes its **entire** environment to the
  server child plus `PORT`, `HOSTNAME`, and `NODE_PATH` (runtime +
  bundled node_modules). No filtering/allowlist.
- **Source:** `cli.js:671–676`, `sqliteRuntime.js:166–172`.
- **Verification:** VERIFIED.
- **Security note:** secrets in launcher env propagate; `npm_config_*`
  vars etc. PASS-THROUGH is total.
- **OpenProxy comparison:** N/A (in-process; env read directly).
- **Unresolved questions:** none.

## Behavior `CLI-ENV-03` — `.env.example` contract

- **Description:** Documents required (`JWT_SECRET`, `INITIAL_PASSWORD`,
  `DATA_DIR`), recommended (`PORT`, `NODE_ENV=production`,
  `API_KEY_SECRET`, `MACHINE_ID_SALT`, `ENABLE_REQUEST_LOGS`,
  `OBSERVABILITY_ENABLED`, `AUTH_COOKIE_SECURE`, `REQUIRE_API_KEY`),
  cloud-sync (`BASE_URL`, `CLOUD_URL`, `NEXT_PUBLIC_*`), proxy vars,
  `SEARXNG_URL`. Notes `INSTANCE_NAME` unused.
- **Source:** `.env.example` (full read).
- **Verification:** VERIFIED as documentation; actual consumption per
  table above.
- **OpenProxy comparison:** OpenProxy env surface differs (`RUST_LOG`,
  `OPENPROXY_*`, `HOST`/`HOSTNAME`, `PORT`, `DATA_DIR`,
  `OPENPROXY_NO_OPEN`, `DASHBOARD_SIDECAR_URL`, `OPENPROXY_WEB_DIR`,
  `OPENPROXY_PROFILE`, `OPENPROXY_URL`, `OPENPROXY_API_KEY`,
  `DISABLE_AUTO_BACKUP`, `MODEL_CATALOG_SYNC` — `src/cli/mod.rs`,
  `config.rs`, `main.rs`). MISMATCH — needs an env-parity table in
  migration docs.
- **Unresolved questions:** whether OpenProxy honors `JWT_SECRET`,
  `API_KEY_SECRET`, `MACHINE_ID_SALT`, `INITIAL_PASSWORD`, proxy vars —
  partially (INITIAL_PASSWORD referenced in main.rs comment; others
  UNKNOWN → grep `reference/openproxy/src` needed in round 2).
