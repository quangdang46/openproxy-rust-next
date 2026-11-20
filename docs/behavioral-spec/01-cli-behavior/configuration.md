# Configuration & Data Directory

Primary sources (all read):
- `reference/9router/src/lib/dataDir.js` (full)
- `reference/9router/src/lib/db/paths.js` (full)
- `reference/9router/cli/hooks/sqliteRuntime.js` `getDataDir` (18–23)
- `reference/9router/cli/src/cli/api/client.js` `getDataDir` (20–26)
- `reference/9router/cli/src/cli/commands/connect.js` `savedEnvPath` (97–103)
- `reference/9router/src/shared/utils/machineId.js` (head ~60 lines)
- `reference/9router/src/lib/auth/dashboardSession.js` (full)
- `reference/9router/src/app/api/auth/login/route.js` (full)
- `reference/9router/src/shared/utils/apiKey.js` (grep excerpt)
- `reference/9router/.env.example` (full)
- `reference/9router/docs/ARCHITECTURE.md` env matrix (~lines 530–545)

## Behavior `CLI-CFG-01` — Data directory resolution

- **Description:** `DATA_DIR` env wins; else platform default:
  - Windows: `%APPDATA%\9router` (fallback `~/AppData/Roaming/9router`)
  - POSIX: `~/.9router`
  - App name hardcoded `"9router"`.
- **Source:** `src/lib/dataDir.js:1–37` (`getDataDir`, `DATA_DIR` export);
  CLI-side duplicates: `sqliteRuntime.js:18–23`, `api/client.js:20–26`,
  `connect.js:97–103` — all implement the same rule independently.
- **Trigger:** module load (server) / each CLI invocation.
- **Inputs:** `DATA_DIR`, `APPDATA`, `HOME`/`os.homedir()`.
- **Processing:** if `DATA_DIR` set: on Windows, a Unix-style absolute
  path (`/…`) is rejected with console.warn → default; `mkdirSync
  recursive` attempted — `EACCES`/`EPERM` → warn + default; other errors
  rethrown.
- **Outputs:** absolute dir path; directory created.
- **Side effects:** creates directory; console warnings.
- **Dependencies:** fs, os.
- **Error cases:** unwritable configured dir → silent fallback to default
  (documented); weird path errors propagate.
- **Edge cases:** `DATA_DIR=""` (empty) → falsy → default. Relative
  `DATA_DIR` → used as-is (relative to cwd!) → PARTIAL risk noted.
- **Verification:** VERIFIED.
- **Test evidence:** none found specifically (UNKNOWN).
- **OpenProxy comparison:** PORTED with different default —
  `ResolvedConfig` falls back to `$DATA_DIR` → `$OPENPROXY_DATA_DIR` →
  default `~/.openproxy` (`src/cli/config.rs:87–88,101–139`); data_dir is
  a **CLI flag** `--data-dir` too (global). 9router has no `--data-dir`
  flag — env only. MISMATCH in flag surface; INTENTIONAL_CHANGE
  candidate (flag is a superset). Windows Unix-path guard: check
  `config.rs` — UNKNOWN.
- **Rust migration requirements:** already resolved in OpenProxy;
  confirm Windows path guard parity if 9router compat matters.
- **Unresolved questions:** whether OpenProxy rejects Unix-style
  DATA_DIR on Windows like 9router does.

## Behavior `CLI-CFG-02` — Files stored under data dir

- **Description (verified locations):**
  - `db/data.sqlite` + `db/backups/` — SQLite DB (`src/lib/db/paths.js:6–9`)
  - `db.json`, `usage.json`, `disabledModels.json`,
    `request-details.json` — LEGACY file paths listed for migration
    (`paths.js:10–15`)
  - `launcher.pid` — CLI singleton record (`launcherProcess.js:13`)
  - `machine-id` — raw machine ID, mode 0600 (`machineId.js:5,19–24`)
  - `auth/cli-secret` — random 32-byte hex, mode 0600 (`machineId.js:7,29–36`;
    `api/client.js:29–30,46–58`)
  - `jwt-secret` — JWT signing secret, mode 0600, generated if absent
    (`dashboardSession.js:12–22`)
  - `connect.env` — saved connect password, mode 0600 (`connect.js:97–126`)
  - `runtime/` — self-healed npm deps + `package.json`
    (`sqliteRuntime.js:25–48`)
  - `mitm/.mitm.pid`, `tunnel/cloudflared.pid`, `tunnel/tailscale.pid`
    — helper process PIDs (cli.js:245–248, 392)
  - `tunnel/` — tunnel state (referenced)
  - `.tray-arm64-attempt` — arm64 tray download cooldown marker
    (`trayRuntime.js:125–127`)
- **Source:** as cited.
- **Verification:** VERIFIED for listed files; other files may exist
  (UNKNOWN full inventory — `src/lib/db/repos/*` and `src/lib/*` not
  exhaustively grepped for DATA_DIR usage).
- **OpenProxy comparison:** PARTIAL — OpenProxy uses `~/.openproxy` with
  `db.json` (per AGENTS.md "~/.openproxy/db.json, admin.key") — different
  filenames/layout; migration path for existing 9router users UNKNOWN.
- **Rust migration requirements:** if user-data migration from 9router is
  in scope, need a documented mapping (SQLite data.sqlite vs openproxy
  schema, machine-id, api keys). Likely OUT of scope — flag for owner.
- **Unresolved questions:** full file inventory under DATA_DIR;
  whether `usageDb` still writes `~/.9router/usage.json` outside DATA_DIR
  (ARCHITECTURE.md claims yes for usage.json/log.txt — but usageDb.js is
  now a shim to SQLite layer per its header → doc may be stale → PARTIAL).

## Behavior `CLI-CFG-03` — Dashboard auth bootstrap (JWT secret, password)

- **Description:**
  - JWT secret: `JWT_SECRET` env if set; else read
    `<dataDir>/jwt-secret`; else generate `crypto.randomBytes(32).hex`,
    write mode 0600. HS256 via `jose`; session token `auth_token` cookie,
    httpOnly, sameSite=lax, 24 h (`SESSION_MAX_AGE_SEC`), `secure` when
    `AUTH_COOKIE_SECURE==="true"` or `x-forwarded-proto: https`.
  - Password: `settings.password` bcrypt hash wins; else env
    `INITIAL_PASSWORD` or literal `"123456"`. First successful login with
    default password from a **non-local** request → 403
    `mustChangePassword` and NO token issued (CVE-2026-56679 mitigation,
    comments cite it).
  - `verifyDashboardPassword` (re-auth): bcrypt compare or plaintext
    compare vs `INITIAL_PASSWORD||"123456"`.
- **Source:** `dashboardSession.js:9–84`; `login/route.js:40–93`.
- **Trigger:** first request needing SECRET (module load); login POST.
- **Inputs:** env, data-dir files, request headers (`isLocalRequest`).
- **Outputs:** cookie / 403 / 401-with-attempts-left.
- **Side effects:** creates `jwt-secret` file; login rate limiter state.
- **Error cases:** bcrypt compare failure → invalid; lockout → 429 +
  Retry-After (`loginLimiter`).
- **Edge cases:** `INITIAL_PASSWORD` set → remote default-password
  lockout skipped (env counts as "changed"); SSO modes (oidc/saml) block
  password login when configured.
- **Verification:** VERIFIED.
- **Test evidence:** `tests/unit/auth-status.test.js`,
  `tests/unit/session-manager.test.js` exist (contents unread →
  PARTIAL relevance).
- **OpenProxy comparison:** PARTIAL — OpenProxy has `core/auth` +
  `server/auth` modules, bcrypt password, `dashboard_initial_password()`
  shown once at startup (`src/main.rs:502–514`) — different UX (generated
  password printed vs fixed `123456` + forced change). Env names:
  `INITIAL_PASSWORD` honored? (`main.rs:425` mentions it in comment —
  VERIFIED referenced). JWT mechanism: `jsonwebtoken` crate dep exists.
  Exact parity UNKNOWN — needs `src/core/auth` audit.
- **Rust migration requirements:** security-critical; document intended
  password bootstrap policy (OpenProxy already diverges with generated
  password → likely INTENTIONAL_CHANGE).
- **Unresolved questions:** OpenProxy JWT/session cookie details;
  whether `jwt-secret` file concept exists.

## Behavior `CLI-CFG-04` — `x-9r-cli-token` machine-id auth (CLI↔server)

- **Description:** The TUI/menu API client authenticates to localhost
  management APIs with header `x-9r-cli-token` =
  `sha256(rawMachineId + "9r-cli-auth" + cliSecret).hex[0:16]`.
  `rawMachineId` = contents of `<dataDir>/machine-id` (written by server
  via `getConsistentMachineId`/`loadRawMachineId`, falling back to
  `machineIdSync()` then random UUID, mode 0600). `cliSecret` =
  `<dataDir>/auth/cli-secret` (random 32B hex, mode 0600; client creates
  it if missing). Server side `dashboardGuard.getCliToken()` computes the
  same value (`salt="9r-cli-auth"`, same secret file) and `hasValidCliToken`
  accepts the header as auth for protected API paths.
- **Source:** `cli/src/cli/api/client.js:16–17,28–66,97`;
  `src/shared/utils/machineId.js:1–49`;
  `src/dashboardGuard.js:9–20` (`CLI_TOKEN_HEADER`, `getCliToken`,
  `hasValidCliToken`); token compared at `dashboardGuard.js` ~line 200+
  (truncated — PARTIAL).
- **Trigger:** every `api/client.js` request (TUI menus, endpoint status).
- **Inputs:** data-dir files; `node-machine-id`.
- **Outputs:** header on HTTP requests to `localhost:<port>`.
- **Side effects:** creates `machine-id`, `auth/cli-secret` files.
- **Error cases:** missing machine-id → `machineIdSync()` fallback →
  random UUID (client and server could diverge if file deleted between
  reads → token mismatch → 401s; self-heals on next server write? —
  UNKNOWN).
- **Verification:** VERIFIED (both sides read; exact middleware acceptance
  path partially read).
- **Test evidence:** none specific found.
- **OpenProxy comparison:** PARTIAL — `consistent_machine_id()` exists
  (`src/server/api`, used at main.rs:726 for API key seeding); whether
  an equivalent CLI-token header auth exists for local management calls →
  UNKNOWN (OpenProxy CLI talks to DB directly or via API with api_key —
  `OPENPROXY_API_KEY`/`--api-key`, different model).
- **Rust migration requirements:** N/A if OpenProxy CLI uses direct DB +
  API-key auth; document model difference.
- **Unresolved questions:** whether remote (non-loopback) requests can
  use cli-token (dashboardGuard tail unread); token scope (full admin vs
  read-only).

## Behavior `CLI-CFG-05` — `connect.env` saved credentials

- **Description:** `9router connect --save` writes
  `<dataDir>/connect.env`:
  `NINE_ROUTER_SERVER=<json-string>` + `NINE_ROUTER_PASSWORD=<json-
  string>`; mode 0600 (chmod enforced even if file pre-exists).
  `loadSavedPassword(server)` returns password only when stored server
  equals current server URL (prevents credential leak to different host).
  Values JSON-quoted; parser tolerates bare values.
- **Source:** `connect.js:95–126`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** PARTIAL — `connect.rs` exists; whether it
  implements `--save`/`connect.env` equivalent → UNKNOWN (ConnectArgs
  fields partially seen; `NINE_ROUTER_PASSWORD` env IS read at
  connect.rs:186 — VERIFIED).
- **Rust migration requirements:** if porting, keep per-server binding +
  0600; OpenProxy equivalent file location likely `~/.openproxy`.
- **Unresolved questions:** OpenProxy saved-credential format/location.

## Behavior `CLI-CFG-06` — Legacy `db.json` write in crash handler

- **Description:** On repeated server crashes the launcher sets
  `settings.mitmEnabled=false` in `<dataDir>/db.json` (legacy JSON DB
  path — current state is SQLite `db/data.sqlite`). Best-effort.
- **Source:** `cli.js:913–922`.
- **Verification:** VERIFIED code; effectiveness PARTIAL (likely stale
  path per ARCHITECTURE.md SQLite migration note).
- **OpenProxy comparison:** N/A (no restart loop, no mitmEnabled JSON).
- **Unresolved questions:** whether `db.json` is still read by anything
  at pinned commit (LEGACY_FILES lists it for migration — probably
  import-only now).

## Behavior `CLI-CFG-07` — `.env` / dotenv loading

- **Description:** No explicit dotenv loading found in `cli.js` or
  `custom-server.js`. Next.js standalone auto-loads `.env*` from its
  project dir (`cli/app` in package; repo root in dev). For the packaged
  CLI, users must export env vars in shell or rely on Next's loading of
  `.env` inside `cli/app` (unlikely present) → effective contract =
  process env. `.env.example` documents the contract but is NOT loaded
  automatically by the CLI (docker `--env-file` is the documented path).
- **Source:** `.env.example`; absence of dotenv imports in cli.js /
  custom-server.js (VERIFIED by full read of both files); Next.js
  convention (external knowledge — PARTIAL).
- **Verification:** PARTIAL.
- **OpenProxy comparison:** OpenProxy config resolution order documented
  in `src/cli/config.rs:1–33` (flags → `OPENPROXY_*` env → config file
  `~/.config/openproxy/config.toml` profiles → defaults). MISMATCH —
  OpenProxy HAS a config file; 9router does not (settings live in DB).
- **Unresolved questions:** whether Next standalone in `cli/app` loads
  `.env` from cwd or traced root — needs runtime test (UNKNOWN).
