# cli-cmd-connectTools — cli/src/cli/commands/connectTools.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/src/cli/commands/connectTools.js` (`resolveTools`) | behavioral-spec (cli) | local | no (pending enable) | diff 12/12, gate pass; crate converted to real API (`resolve_tools(&Value) -> Result<Vec<ToolInfo>,String>` + `TOOL_IDS`/`CLAUDE_MODELS`/`strip_trailing_commas`, JS String/trim/toLowerCase coercion preserved) with `napi-compat` bridge; 12/12 recorded cases replayed, 8 unit tests | RUST_PASS |

Notes: re-recorded on this machine (stale recording hash from mass-bridge);
12 cases, 11 threw in JS. Fixed clippy collapsible_if + fmt; added
`non_snake_case = "allow"` to Cargo.toml lints because the crate name
`cli-cmd-connectTools` produces a non-snake-case lib name. Small unit;
`enable` is safe later.
