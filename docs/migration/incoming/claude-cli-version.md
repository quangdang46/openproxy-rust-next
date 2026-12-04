# claude-cli-version — open-sse/utils/claudeCliVersion.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/utils/claudeCliVersion.js` (version state + all version logic ported; JS keeps only bridge-incompatible adapter: async npm `lookup`/`ensureClaudeCliVersion` scheduling and `applyClaudeCliVersion` `instanceof Headers` handling) | behavioral-spec — claude-cli area | local | yes | diff 1/1 (re-recorded, CRLF stale fingerprint), gate pass; crate converted to real API (`get_claude_cli_version() -> String`, `set_claude_cli_fallback`, `set_claude_cli_current`, `is_claude_cli_version`, `compare_claude_cli_versions`, `pinned_claude_cli_version`, `DEFAULT_CLAUDE_CLI_FALLBACK`) with `napi-compat` bridge; 1/1 recorded case replayed, 4 unit tests; vitest claude-cloaking 17/17, claude-header-forwarding 20/22 (2 known-fails), golden-url-header claude cases pass | RUST_PASS |

Notes: the original module state is `fallback`, `current`, `nextCheckAt`,
`inflight`, `pinned`. `fallback`/`current` are owned by the Rust `Mutex`
in `src/port.rs`: `setClaudeCliFallback` → `set_claude_cli_fallback`
(valid `x.y.z` + strictly-greater guard, same as JS) and the `current =
version` write inside `lookup` → `set_claude_cli_current` (unconditional,
JS validates `VERSION_RE` first). `nextCheckAt`/`inflight` are pure fetch
scheduling — nothing but `ensureClaudeCliVersion` reads them — and stay
JS-side; `pinned` is duplicated as a JS boolean that only gates whether
the fetch runs (the pinned *value* is read by Rust's `PINNED`).
`applyClaudeCliVersion` stays JS because it branches on
`instanceof Headers`/`Array`/plain object, which cannot cross the bridge;
it calls the Rust `getClaudeCliVersion` for the version, so there is no
state split. `setClaudeCliFallback`/`setClaudeCliCurrent` are
`#[napi]` adapter exports in `src/napi.rs` (same pattern as
`dedupeToolsEdits`), not recorded units.
