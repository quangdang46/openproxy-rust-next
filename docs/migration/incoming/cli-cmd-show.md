# cli-cmd-show — cli/src/cli/commands/show.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/src/cli/commands/show.js` (sole export `run` js_only) | behavioral-spec (cli area) | local | no (pending enable) | n/a | PARTIAL |

Notes: `run` iterates the TOOLS registry calling `tool.show()`/`tool.paths()`
to print per-tool config/state — local filesystem/config IO that cannot
cross the JSON wire. The analyzer had marked it portable (async + prints are
supported), so it was hand-moved to `js_only` in `rust-anything.json`;
`rust-anything refresh` regenerated bindings, and the stray `#[napi] run`
export (which collided with the `run` helper and had an unportable
`&mut String` stdout param anyway) was removed from `src/lib.rs`. `port.rs`
keeps the stub per all-js_only precedent. Crate builds clean.
