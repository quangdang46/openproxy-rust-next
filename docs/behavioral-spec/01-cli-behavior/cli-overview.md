# CLI Overview — Package Structure & Dispatch

## Behavior `CLI-OVR-01` — Two-artifact repo layout

- **Description:** 9Router publishes two artifacts from one repo: the
  Next.js dashboard/gateway (`9router-app`, root `package.json`) and the npm
  CLI launcher (`9router`, `cli/package.json`). The CLI bundles a pre-built
  Next standalone server under `cli/app/` at publish time.
- **Source:** `reference/9router/package.json` lines 1–41 (name `9router-app`,
  scripts `dev`/`build`/`start`); `reference/9router/cli/package.json` lines
  1–10 (`"name": "9router"`, `"bin": { "9router": "./cli.js" }`, `"files":
  ["cli.js","src","hooks","app","README.md","LICENSE"]`);
  `reference/9router/CLAUDE.md` "What this is" section (authoritative summary).
- **Trigger:** `npm i -g 9router` → npm links `cli.js` as `9router` command.
- **Processing:** `cli/scripts/build-cli.js` produces `cli/app/` containing
  the Next standalone server (`custom-server.js` preferred, else
  `server.js`). `cli/package.json` `files` whitelist ships only
  `cli.js`, `src`, `hooks`, `app`, README, LICENSE.
- **Side effects:** `postinstall` script runs `hooks/postinstall.js`
  (see `CLI-RUN-02`).
- **Dependencies:** Node `>=20.18.1` (`engines` in `cli/package.json`).
- **Error cases:** If `cli/app/custom-server.js` and `cli/app/server.js` are
  both absent, `cli.js` exits 1 with "Standalone build not found" (see
  `startup-lifecycle.md` `CLI-START-04`).
- **Verification:** VERIFIED.
- **OpenProxy comparison:** MISMATCH-by-design — OpenProxy is a single Rust
  binary; no launcher/child split, no `cli/app` bundle. `reference/openproxy`
  `Cargo.toml` (`[package] name = "openproxy"`), `src/main.rs` (single
  `#[tokio::main]`). See `openproxy-comparison.md`.
- **Rust migration requirements:** none for packaging parity (different
  distribution model); behavioral parity concerns are in the other spec files.
- **Unresolved questions:** whether published tarball `app/` contents ever
  diverge from repo `custom-server.js` — `cli-build-artifacts.test.js` only
  tests copy helpers.

## Behavior `CLI-OVR-02` — npm scripts (root package)

- **Description:** Root scripts run the Next app directly (dev on port 20127,
  custom-server start on 20128), plus `cli:pack`/`cli:publish` delegating to
  `cli/`.
- **Source:** `reference/9router/package.json` lines 9–21:
  `"dev": "next dev --port 20127"`, `"start": "node custom-server.js --port
  20127"` (note: start script default port is **20127**, while CLI default is
  **20128**), `"start:bun": "bun ./.next/standalone/custom-server.js"`,
  `"cli:pack": "npm --prefix cli run pack:cli"`.
- **Trigger:** manual `npm run dev|build|start` in repo checkout.
- **Processing/outputs:** standard Next.js lifecycle; `postbuild` runs
  `scripts/copy-standalone-assets.mjs`.
- **Error cases:** none specific observed.
- **Verification:** VERIFIED (script text); runtime behavior of each script
  not executed — PARTIAL for actual dev/start behavior.
- **OpenProxy comparison:** OpenProxy has `scripts/dev.sh` + `cargo build`
  (`reference/openproxy/AGENTS.md`), different toolchain — MISMATCH (expected;
  distribution differs).
- **Unresolved questions:** port discrepancy 20127 vs 20128 is intentional
  (dev vs prod); confirmed by README/CLAUDE.md but not by code comment.

## Behavior `CLI-OVR-03` — cli.js top-level dispatch order

- **Description:** `cli.js` executes subcommand fast-paths **before** any
  runtime self-heal or server logic. Order:
  1. `args[0]==="xai" && args[1]==="video"` → `commands/xaiVideo.run()`
  2. `args[0]==="connect" || args[0]==="show"` → respective `run()`
  3. `ensureSqliteRuntime({silent:true})` then `ensureTrayRuntime({silent:true})`
     (best-effort, wrapped in try/catch)
  4. Argument parsing loop for launcher flags
  5. Standalone-server existence check
  6. `stopPreviousInstance(port)` → `startServer(updatePromise)`
- **Source:** `reference/9router/cli/cli.js` lines 78–113 (subcommand
  dispatch + self-heal), 146–198 (arg parse), 552–596 (server check +
  startup).
- **Trigger:** any `9router ...` invocation.
- **Inputs:** `process.argv.slice(2)` (`cli.js:78`).
- **Processing:** subcommands return `process.exit(code)` on completion;
  launcher path falls through to async startup.
- **Outputs:** subcommands print to stdout; launcher prints spinner/menu.
- **Side effects:** subcommand paths do **not** touch runtime deps, PID
  files, or spawn the server (comment at `cli.js:80–81`).
- **Dependencies:** `commands/xaiVideo.js`, `commands/show.js`,
  `commands/connect.js`, `hooks/sqliteRuntime.js`, `hooks/trayRuntime.js`.
- **Error cases:** subcommand `run()` rejection → `console.error("❌ …")` +
  `process.exit(1)` (`cli.js:87–89, 100–103`).
- **Edge cases:** `9router xai` without `video`, or `9router xai video
  --help` — `xai video` check requires both tokens; `xai video --help` still
  enters xaiVideo path which prints its own help. `9router connect`/`show`
  bypass flag parsing entirely — `--port` etc. are meaningless there.
- **Verification:** VERIFIED (code read; not executed).
- **OpenProxy comparison:** PARTIAL — OpenProxy parses all args via clap
  first (`src/main.rs:24` `Cli::parse()`), then dispatches `Command::*`
  subcommands including `Connect`/`Show` (`src/main.rs:346–359`) and
  `XaiVideo`-equivalent? — `Command` enum (`src/cli/mod.rs:196–337`) has no
  `xai video` entry → **MISMATCH** (OpenProxy lacks the xAI video CLI).
- **Rust migration requirements:** preserve "subcommands must not require
  server/runtime" property; decide whether unknown first tokens should fall
  through to launcher flags (9router silently ignores unknown args — see
  `cli-arguments.md`).
- **Unresolved questions:** none for dispatch order.

## Behavior `CLI-OVR-04` — Published-file whitelist & runtime layout

- **Description:** The installed package contains `cli.js`, `src/` (menus,
  utils, tray, commands, api client), `hooks/` (postinstall, sqliteRuntime,
  trayRuntime), `app/` (bundled server), `README.md`, `LICENSE`.
- **Source:** `reference/9router/cli/package.json` `"files"` array (lines
  ~14–20); directory listing of `reference/9router/cli/`.
- **Verification:** VERIFIED.
- **OpenProxy comparison:** N/A — single static binary; no runtime file
  layout besides data dir.
- **Unresolved questions:** none.

## Behavior `CLI-OVR-05` — Version sources

- **Description:** CLI version comes from `cli/package.json` `version`
  (`0.5.119` at pinned commit), independent of root app version. `--version`
  prints it; update check compares it against `registry.npmjs.org/9router/
  latest`.
- **Source:** `cli/package.json` line 3; `cli.js:65` (`require("./package.json")`),
  `cli.js:194–197` (`--version` handler), `cli.js:486–530` (`checkForUpdate`).
- **Verification:** VERIFIED.
- **OpenProxy comparison:** OpenProxy version via `env!("OPENPROXY_VERSION")`
  resolved by `build.rs` (tag → git tag → CARGO_PKG_VERSION) —
  `src/cli/mod.rs:69–78`. PARTIAL (different versioning pipeline, same
  concept). OpenProxy has no npm-registry update check equivalent found —
  UNKNOWN whether any update mechanism exists.
- **Unresolved questions:** whether OpenProxy has any self-update path.
