# CLI Arguments & Commands (9Router)

All line numbers refer to `reference/9router/cli/cli.js` unless noted.

## Behavior `CLI-ARG-01` — Launcher flag parsing

- **Description:** Sequential scan of `process.argv.slice(2)`; recognized flags:

  | Flag | Long | Effect |
  |------|------|--------|
  | `-p`, `--port <port>` | yes | `port = parseInt(next,10) \|\| 20128` |
  | `-H`, `--host <host>` | yes | `host = next \|\| "0.0.0.0"` |
  | `-n`, `--no-browser` | yes | `noBrowser = true` (parsed but see note) |
  | `-l`, `--log` | yes | `showLog = true` → child stdio `inherit`, else stderr piped to ring buffer |
  | `--skip-update` | only long | `skipUpdate = true` → `checkForUpdate` resolves null |
  | `-t`, `--tray` | yes | `trayMode = true`, `process.env.TRAY_MODE="1"` |
  | `-h`, `--help` | yes | print usage, `exit(0)` |
  | `-v`, `--version` | yes | print `pkg.version`, `exit(0)` |

- **Source:** `cli.js:146–198` (defaults at 147–152, loop at 154–198).
- **Trigger:** launcher path (not `connect`/`show`/`xai video`).
- **Inputs:** argv tokens; flag values are the **next** token regardless of
  whether it starts with `-` (e.g. `--port --host` → `parseInt("--host")` →
  NaN → `|| DEFAULT_PORT` → 20128, and `--host` is consumed as the value).
- **Processing:** linear `if/else` chain; unknown tokens are **silently
  ignored** (no else branch, no error).
- **Outputs:** none directly; flags mutate module-level `port`, `host`,
  `noBrowser`, `skipUpdate`, `showLog`, `trayMode`.
- **Side effects:** `--tray` sets env `TRAY_MODE=1` in the launcher process
  (propagated to child via `buildEnvWithRuntime(process.env)` spread at
  `cli.js:672`).
- **Dependencies:** none.
- **Error cases:** `--port abc` → NaN → falls back to 20128 silently.
  `--port` as last arg → `args[i+1]` is `undefined` → NaN → default.
- **Edge cases / notes:**
  - `noBrowser` is parsed but **never read** anywhere in `cli.js` — the
    interface menu always offers "Web UI (Open in Browser)"; the browser is
    only opened on user selection (`cli.js:825–829`) or tray dashboard click.
    `--no-browser` is effectively a no-op in the current code → PARTIAL
    (dead flag; may be honored by older flows or reserved).
  - `--skip-update` + non-TTY stdin + not tray → auto tray mode
    (`cli.js:201–204`).
  - Flags may appear in any order and repeat; last wins for `--port`/`--host`.
- **Verification:** VERIFIED (code read). Runtime not executed.
- **OpenProxy comparison:** PARTIAL/MISMATCH — OpenProxy uses clap derive
  (`src/cli/mod.rs:68–156`): `--host`/`--port` are **global flags with env
  fallbacks** (`HOSTNAME`, `PORT`; defaults `127.0.0.1`/`4623`), plus global
  `--data-dir`, `--robot`, `-v`, `-q`, `--color`, `--profile`, `--url`,
  `--api-key`, `--dashboard-sidecar-url`, `--web-dir`, `--no-open`.
  Differences: OpenProxy rejects unknown args (clap), binds loopback by
  default (9router binds `0.0.0.0`), has no `--tray`/`--log`/`--skip-update`
  flags, has `--robot`/`--no-open` which 9router lacks (9router has
  `--no-browser`, unused). Port default 4623 vs 20128 — INTENTIONAL_CHANGE
  presumably (different product), flag for owner confirmation.
- **Rust migration requirements:** decide final flag surface; if 9router
  compat is required, add hidden/compat flags or a `9router`-named alias.
  Port-parsing must replicate `parseInt || default` leniency or document
  stricter clap behavior as INTENTIONAL_CHANGE.
- **Unresolved questions:** whether `--no-browser` is consumed by code paths
  outside `cli.js` (grep shows no other reader in `cli/`); whether
  `TRAY_MODE` env is read by the server bundle — UNKNOWN (grep `TRAY_MODE`
  found only `cli.js:169,203` and one hit under `src/lib`; see
  environment-variables.md).

## Behavior `CLI-ARG-02` — `--help` output

- **Description:** Prints usage block listing options and the three
  subcommands (`connect`, `show`, `xai video`), then `exit(0)`.
- **Source:** `cli.js:170–193`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** clap auto-generates `--help`; command set is a
  superset (`provider|key|pool|combo|models|tunnel|mitm|tool|connect|show|
  translator|media|route|completion|schema|doctor|server|auth|usage|logs|
  quota|chat|settings|db|sync|pxpipe`) — `src/cli/mod.rs:196–337`. MISMATCH
  in surface; parity decision needed per command.
- **Unresolved questions:** none.

## Behavior `CLI-ARG-03` — `--version`

- **Description:** `console.log(pkg.version)` → e.g. `0.5.119`, exit 0.
- **Source:** `cli.js:194–197`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** clap `version = env!("OPENPROXY_VERSION")`
  (`src/cli/mod.rs:77`); `--version`/`-V` handled by clap. PARTIAL parity.

## Behavior `CLI-ARG-04` — Subcommand `connect`

- **Description:** `9router connect <server-url> [options]` configures local
  CLI tools (Claude Code, Codex, OpenCode, Droid, Crush, Kilo, Cline, Pi,
  Omp) to point at a **remote** 9router server. No local server, no runtime
  deps. Options: positional URL (or first non-flag arg), `--tools <csv>`,
  `--password`, `--save`, `--key-name`, `--api-key`, `--model`,
  `--fable|--opus|--sonnet|--haiku <model>`, `--print-env`, `--reset`,
  `-h/--help`. Env `NINE_ROUTER_PASSWORD` supplies password.
- **Source:** `cli/src/cli/commands/connect.js` — HELP text lines 15–50,
  `parseArgs` 52–80, `normalizeServerUrl` 82–88, `run`/`runConnect`
  261–407. Tool registry `connectTools.js` `TOOLS` array line 538
  (`[claude, codex, opencode, droid, crush, kilo, cline, pi, omp]`).
- **Trigger:** `args[0]==="connect"` (`cli.js:96–105`).
- **Inputs:** argv; env `NINE_ROUTER_PASSWORD`, `DATA_DIR` (for saved
  password file), TTY for prompts.
- **Processing:** select tools (flag → TTY multiselect → default `claude`);
  `--reset` removes settings and exits; else normalize URL to origin; warn
  on plain-HTTP remote; login via `POST /api/auth/login` → `auth_token`
  cookie (or use `--api-key`); `--save` writes `connect.env` (mode 600)
  bound to server URL; get-or-create API key named `cli-<hostname>` (≤64
  chars); fetch server-side model choices via `/api/cli-tools/<tool>-
  settings`; validate models against `GET /v1/models`; apply per-tool
  config writers; print summary + optional `--print-env` vars.
- **Outputs:** per-tool config files written (backup `*.bak-9router` first,
  mode 0600); console summary; API key **masked** (`xxxxxx…xxxx`,
  `maskKey` lines 90–93).
- **Side effects:** network calls to remote server; writes tool config files
  under user home; may create a new API key on the server.
- **Dependencies:** `connectTools.js` (9 tool writers), `enquirer` (prompts),
  global `fetch`.
- **Error cases:** bad URL → `new URL` throw → `❌` + exit 1; login failure
  → error with saved-password hint; HTTP 401 on `/api/keys` → "Unauthorized
  listing API keys"; tool apply failure counted → exit 1 if any failed or
  skipped; Ctrl+C at prompt → exit 130.
- **Edge cases:** non-TTY without `--password`/env → error (line 133);
  `--api-key` skips login so server models can't be fetched → warns to pass
  model flags; tools with no model anywhere are skipped → exit 1; Claude
  tiers unset on server are left unset; `--reset` ignores URL.
- **Test evidence:** `tests/unit/cli-connect.test.js` (parseArgs, URL
  normalize, cookie extract, maskKey, tool writers).
- **Verification:** VERIFIED (source read; helpers unit-tested upstream).
- **OpenProxy comparison:** PORTED — `reference/openproxy/src/cli/connect.rs`
  (1302 lines) + `connect_tools.rs` (1745 lines). Supports same 9 tools,
  recognizes both `openproxy` and `9router` provider keys
  (`connect_tools.rs:22–24`), reads `NINE_ROUTER_PASSWORD` env
  (`connect.rs:186`), writes `openproxy` provider key. Differences to audit:
  exact flag parity (`ConnectArgs` in `connect.rs:17–95`), saved-password
  file format/location (`~/.openproxy` vs `~/.9router/connect.env`?),
  exit-code parity. → PARTIAL pending diff audit.
- **Rust migration requirements:** already implemented in OpenProxy; verify
  behavioral parity (masking format, file modes, backup naming, exit codes).
- **Unresolved questions:** does OpenProxy `connect` keep `connect.env`
  compat path or use its own? Does it support `--save`? Check
  `connect.rs` ConnectArgs fields (lines 34–95 partially seen: `reset`,
  `tools`, api-key/password env-hidden args, url...). → UNKNOWN details.

## Behavior `CLI-ARG-05` — Subcommand `show`

- **Description:** `9router show [tool…] [--tools csv] [--json]` prints the
  9router settings each CLI tool's **local** config currently holds:
  base URL, masked API key, models, `active` flag where applicable.
  Read-only, offline, never contacts a server.
- **Source:** `cli/src/cli/commands/show.js` — HELP 11–27, `parseArgs`
  29–43, `inspect` 46–60, `printRecord` 62–83, `run` 85–101.
- **Trigger:** `args[0]==="show"` (`cli.js:96–105`).
- **Inputs:** positional tool names or `--tools`; `--json` for machine output.
- **Processing:** resolve tools (default: all `TOOLS`); per tool call
  `tool.show()` reading local files only; mask API key; collect records.
- **Outputs:** human-readable per-tool blocks, or JSON array; exit 1 if any
  tool record has `error`, else 0.
- **Side effects:** none (read-only).
- **Dependencies:** `connectTools.js` (`TOOLS`, `resolveTools`), `maskKey`
  from `connect.js`.
- **Error cases:** unknown tool name → `resolveTools` throws → `❌` exit 1;
  per-tool read/parse error captured into `record.error` (printed ❌,
  contributes to exit 1); unknown `--flag` → throw.
- **Edge cases:** `--json` still masks keys; `active===false` renders an
  "(9router present but not the active provider)" note.
- **Test evidence:** `tests/unit/cli-show.test.js` (empty-home all-tools
  report, offline guarantee via fetch spy, masking).
- **Verification:** VERIFIED.
- **OpenProxy comparison:** PORTED — `Command::Show` →
  `cli_connect::run_show(args, ctx)` (`src/main.rs:353–358`,
  `src/cli/connect.rs` `ShowArgs`). Claims "read-only and offline —
  contacts no server, masks API keys" (`src/cli/mod.rs:241–245`). PARTIAL —
  parity of output shape/exit codes needs diff.
- **Unresolved questions:** whether OpenProxy `show` detects "9router"
  provider entries as well as "openproxy" (it claims both at
  `connect_tools.rs:22–24` — VERIFIED for detection constants).

## Behavior `CLI-ARG-06` — Subcommand `xai video`

- **Description:** `9router xai video` generates a Grok Imagine video through
  the **already-running** local gateway: `POST /v1/videos/generations` →
  poll `GET /v1/videos/{request_id}` → download `video.url` → atomic rename
  to `--output` (default `video.mp4`). Never prints tokens/auth headers.
- **Source:** `cli/src/cli/commands/xaiVideo.js` — HELP 25–44, `parseArgs`
  50–80, `sanitizeText` 46–48 (Bearer redaction), constants 16–23
  (default model `xai/grok-imagine-video`, port 20128, host 127.0.0.1,
  timeout 600 s, poll 5 s, terminal statuses set).
- **Trigger:** `args[0]==="xai" && args[1]==="video"` (`cli.js:82–91`).
- **Inputs:** `--prompt` (required), `--output/-o`, `--model`,
  `--duration`, `--aspect-ratio`, `--resolution`, `--image`, `--timeout`,
  `--port/-p`, `--host/-H`, `--api-key` (or env `NINE_ROUTER_API_KEY`),
  `--poll-interval-ms`, `-h/--help`.
- **Processing:** see header comment lines 1–9; implementation lines 80–300
  (not fully read — PARTIAL for internal request/poll/download details).
- **Outputs:** MP4 file; progress on stdout; exit code via `process.exit`.
- **Side effects:** writes output file (+ transient `.part`), network calls
  to gateway.
- **Dependencies:** none beyond Node stdlib (`http`, `https`, `fs`, `path`).
- **Error cases:** unknown option → throw → exit 1; failed job status →
  non-zero, no output file, `.part` cleaned; poll timeout → non-zero;
  download failure cleans `.part`; missing API key → error (exact message
  UNKNOWN — lines 80+ unread).
- **Test evidence:** `tests/unit/cli-xai-video.test.js` — full happy path,
  `x-connection-id` pinning, failed job, timeout, download failure, no auth
  material in output (stub HTTP server).
- **Verification:** PARTIAL (dispatch + args + constants verified; poll/
  download internals skimmed only).
- **OpenProxy comparison:** **MISMATCH — no equivalent found.** `Command`
  enum (`src/cli/mod.rs:196–337`) has no `xai`/`video` subcommand; media
  commands live under `Command::Media` (`src/cli/media.rs`) — whether it
  covers video generation is UNKNOWN (file not read).
- **Rust migration requirements:** either port `xai video` or document as
  INTENTIONAL_CHANGE/dropped; check `openproxy media` surface first.
- **Unresolved questions:** does `openproxy media` include Grok Imagine
  video generation? Does 9router also expose video via HTTP API only?

## Behavior `CLI-ARG-07` — Unknown/invalid invocation handling

- **Description:** Unknown first tokens (e.g. `9router frobnicate`) fall
  through to launcher flag parsing, which silently ignores them → normal
  server startup. `9router connect`/`show`/`xai video` with bad args →
  `❌ <msg>` + exit 1 via the `.catch` in `cli.js:84–89,98–103`.
- **Source:** `cli.js:82–105`, `cli.js:154–198` (no else in flag loop).
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH — clap errors on unknown args/subcommands
  with exit code 2 and usage text. INTENTIONAL_CHANGE candidate (stricter is
  arguably better) — flag for owner decision.
- **Unresolved questions:** none.
