# cli-cmd-connectTools — cli/src/cli/commands/connectTools.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/src/cli/commands/connectTools.js` (`resolveTools`) | behavioral-spec (cli) | local | no (pending enable) | diff 12/12, gate pass | RUST_PASS |

Notes: re-recorded on this machine (stale recording hash from mass-bridge);
12 cases, 11 threw in JS. Fixed clippy collapsible_if + fmt; added
`non_snake_case = "allow"` to Cargo.toml lints because the crate name
`cli-cmd-connectTools` produces a non-snake-case lib name. Small unit;
`enable` is safe later.
