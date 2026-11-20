# Logging & Diagnostics

Primary sources:
- `reference/9router/cli/cli.js` lines 30–63 (spinner), 660–661, 677–683,
  891–942 (crashLog ring buffer + crash report)
- `reference/9router/src/lib/consoleLogBuffer.js` (head ~60 lines)
- `reference/9router/src/sse/utils/logger.js` (head ~80 lines)
- `reference/9router/src/lib/db/repos/requestDetailsRepo.js` lines 1–55
- `reference/9router/src/instrumentation.js`
- `reference/9router/src/app/api/translator/console-logs/route.js` +
  `stream/route.js` (existence only — unread)
- `reference/9router/docs/ARCHITECTURE.md` observability section
- `reference/9router/src/lib/usageDb.js` (shim header)

## Behavior `CLI-LOG-01` — Launcher console output modes

- **Description:**
  - Default (`--log` off): child stdio = `["ignore","ignore","pipe"]` —
    server stdout discarded, stderr captured into `crashLog` ring buffer
    (max 50 lines, `CRASH_LOG_LINES`).
  - `--log`/`-l`: child stdio `"inherit"` — full server logs to
    launcher's stdout/stderr.
  - Launcher itself prints: startup spinner (`Starting 9router vX...`),
    network-exposed warning, interface menu, exit messages.
- **Source:** `cli.js:660–661` (constants), `cli.js:663–689` (spawn +
  stderr capture), `cli.js:930–936` (crash log dump on restart).
- **Trigger:** every spawn; crash restart.
- **Inputs:** `--log` flag.
- **Outputs:** human console output; on crash prints "--- Server crash
  log ---" + buffered stderr lines.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** PARTIAL — OpenProxy uses `tracing` with
  `EnvFilter` from `RUST_LOG`/`-v` flags and a `ConsoleLogMakeWriter`
  feeding `shared_console_log_buffer()` (`src/main.rs:404–413`);
  startup banner to stderr (main.rs:486–515). No child stdio concept.
  `--log` ≈ `RUST_LOG=debug`/`-vv` — different granularity.
- **Rust migration requirements:** none structural; ensure server logs
  are reachable (OpenProxy writes tracing to log file via
  ConsoleLogMakeWriter + `$DATA_DIR/openproxy.log` per main.rs:505
  comment).
- **Unresolved questions:** whether OpenProxy has an equivalent
  "last-50-lines crash dump" UX — probably not needed.

## Behavior `CLI-LOG-02` — Spinner widget

- **Description:** `createSpinner(text)` — braille frames at 80 ms,
  TTY-only; `stop()` clears line (`\r\x1b[K`); `succeed`/`fail` print
  ✅/❌ lines. Used for "Starting…", "Starting server…", boot wait.
- **Source:** `cli.js:30–63`; usages at 591, 692, 778, 801–803.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH/N/A — no spinner; banner + tracing.
- **Unresolved questions:** none.

## Behavior `CLI-LOG-03` — In-server console log capture (observability)

- **Description:** `initConsoleLogCapture()` (installed by
  instrumentation.js on nodejs runtime) monkey-patches console methods,
  batches lines (flush 100 ms or 50 lines) into a global ring buffer +
  EventEmitter `"lines"` events; strips ANSI codes; serves dashboard
  `/api/translator/console-logs` (+ `/stream` SSE) endpoints.
- **Source:** `src/lib/consoleLogBuffer.js:1–60` (head); consumers:
  `src/instrumentation.js`, `src/app/api/translator/console-logs/*`,
  `src/app/layout.js` (grep hits).
- **Trigger:** Next.js server boot; every console.* call.
- **Inputs:** console args (strings, Errors → stack, objects → JSON).
- **Outputs:** buffered log lines for UI; emitter events.
- **Side effects:** global state patch; `setMaxListeners(50)`.
- **Verification:** PARTIAL (head read; buffer size/eviction policy not
  seen in first 60 lines — check CONSOLE_LOG_CONFIG in
  `src/shared/constants/config.js`, unread).
- **OpenProxy comparison:** PORTED — `ConsoleLogMakeWriter` +
  `shared_console_log_buffer` (`src/main.rs:16,404–413`) feeds tracing
  output into a shared buffer; presumably similar `/api` endpoints exist
  (unverified). PARTIAL.
- **Unresolved questions:** buffer capacity/eviction in both impls;
  OpenProxy console-logs API routes.

## Behavior `CLI-LOG-04` — Request logger (`LOG_LEVEL`)

- **Description:** `src/sse/utils/logger.js` — leveled logger
  (DEBUG/INFO/WARN/ERROR, default INFO via `LOG_LEVEL` env); colored
  rotating tag dots correlate request lines by session seed
  (`tagForSession`/`nextTag`); `errorLine` bypasses level (errors never
  hidden); `fmtThink` formats thinking intent for request lines.
- **Source:** `src/sse/utils/logger.js:1–80` (head).
- **Verification:** PARTIAL (head only; rest of file unread — emit
  functions beyond line 80 unknown).
- **OpenProxy comparison:** UNKNOWN — OpenProxy uses `tracing` events
  instead; per-request correlation tags likely absent → MISMATCH
  candidate (cosmetic).
- **Unresolved questions:** full logger API surface.

## Behavior `CLI-LOG-05` — Usage/request-details persistence & observability config

- **Description:** `requestDetailsRepo.getObservabilityConfig()` resolves
  (cached 5 s):
  - If `ENABLE_REQUEST_LOGS` env is set (any value): enabled =
    `toLowerCase()==="true"`; other knobs from settings or env
    `OBSERVABILITY_MAX_RECORDS` (200), `OBSERVABILITY_BATCH_SIZE` (20),
    `OBSERVABILITY_FLUSH_INTERVAL_MS` (5000),
    `OBSERVABILITY_MAX_JSON_SIZE` (5 → ×1024 bytes).
  - Else: `OBSERVABILITY_ENABLED !== "false"` fallback ANDed with UI
    setting `enableObservability` if boolean.
  - Catch-all → disabled with defaults.
  - Buffered writes flush by batch/interval; `usageRepo.appendRequestLog`
    is a **no-op stub** (`{}` — legacy `log.txt` path removed).
- **Source:** `src/lib/db/repos/requestDetailsRepo.js:1–55`;
  `src/lib/db/repos/usageRepo.js:783`; `src/app/api/settings/route.js:23`.
- **Trigger:** request-detail recording during request handling.
- **Inputs:** env vars; `settings` DB row.
- **Outputs:** request detail records (DB), console/translator logs.
- **Side effects:** DB writes (batched); 5 s config cache.
- **Error cases:** config load failure → disabled defaults (fail-closed
  for observability).
- **Verification:** VERIFIED (config resolution); write path PARTIAL.
- **OpenProxy comparison:** UNKNOWN — OpenProxy has usage/request-details
  DB tables + retention cleanup (main.rs:626–718); observability env
  parity unverified.
- **Unresolved questions:** whether OpenProxy honors
  `ENABLE_REQUEST_LOGS`/`OBSERVABILITY_*`; `log.txt`/`usage.json` legacy
  files are dead in 9router now (stub) → ARCHITECTURE.md stale on this
  point (VERIFIED stub at usageRepo.js:783).

## Behavior `CLI-LOG-06` — Autostart log files (macOS launchd)

- **Description:** launchd plist redirects stdout/stderr to
  `/tmp/9router.log` and `/tmp/9router.error.log`.
- **Source:** `autostart.js:184–187`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** N/A.

## Behavior `CLI-LOG-07` — Docker/daemon logging

- **Description:** No file logging configured by CLI; Docker gets
  stdout/stderr → `docker logs`. `next.config`/Next may write its own
  logs. `logs/` dir for deep request logs per ARCHITECTURE.md:520
  (repo-relative `logs/`, not data dir).
- **Source:** ARCHITECTURE.md:518–520; cli.js absence of log-file code.
- **Verification:** PARTIAL.
- **OpenProxy comparison:** OpenProxy writes `$DATA_DIR/openproxy.log`
  for detached server (main.rs:505 comment) — PARTIAL parity.
- **Unresolved questions:** exact OpenProxy log file path/rotation.
