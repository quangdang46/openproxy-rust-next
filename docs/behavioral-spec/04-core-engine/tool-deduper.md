# toolDeduper — pre-dispatch tool normalization

Source: `js/9router/open-sse/utils/toolDeduper.js` (9Router
`open-sse/utils/toolDeduper.js`, ~117 lines).
Crate: `rust/tool-deduper` (N-API).

## Ported (RUST_PASS)

- `dedupeTools(tools, opts = {})` — the only export; fully ported.

### Behavior

- Non-array or empty `tools` → `{ tools, stripped: [] }` with the **same**
  `tools` reference (JS adapter short-circuits this before the bridge so
  reference identity and non-JSON values are preserved).
- `names = tools.map(getToolName)` where
  `getToolName(t) = t?.name || t?.function?.name || ""` (JS `||` chain,
  any truthy value preserved, `""` fallback).
- `DEDUP_RULES` (Claude clients only, `opts.clientTool === "claude"`):
  - Exa MCP trigger (`mcp__exa__web_search_exa`/`mcp__exa__web_fetch_exa`)
    strips `WebSearch`, `WebFetch`, `mcp__workspace__web_fetch`.
  - Tavily MCP trigger strips the same three names.
  - `mcp__browsermcp__*` (regex `^mcp__browsermcp__`) strips
    `mcp__Claude_in_Chrome__*` (regex `^mcp__Claude_in_Chrome__`).
  - String patterns are strict `===`; regex patterns are flagless `^lit`
    prefixes — equivalent to `starts_with` on the `String(name)` coercion.
- DeepSeek dedup: `isDeepSeekModel(opts.model)` — same predicate as
  `rust/provider-models` (`(?i)^deepseek-` after stripping a trailing
  `(level)` suffix and taking the last `/` segment; non-strings → false).
  **Inlined**, not linked: depending on `models-rs` leaks its napi exports
  (including its own `rustAnythingWireInit`) into this cdylib and breaks
  the wire buffers.
  Duplicate names → later indices dropped (`toDrop`), first wins.
- `cleanStrippedToolReferences(opts.messages, toStrip)`: inside
  `tool_result` blocks (`type === "tool_result"`, array `content`),
  `tool_reference` parts naming a stripped tool are removed; empty
  remainder → replaced by `{type:"text", text:"[Tool X is unavailable]\n…"}`.
  Runs only when `toStrip`/`toDrop` are non-empty and `toStrip` non-empty.
- `stripped` = dropped tools' names (index order) concat `toStrip`
  (insertion order).

### N-API mutation boundary

`cleanStrippedToolReferences` mutates `opts.messages` in place — impossible
across the bridge. The port returns `edits: [{msg, block, content}]` via a
second export `dedupeToolsEdits`; the JS adapter replays them. Same pattern
as `codexToolSchema`'s count-returning export. `dedupeToolsEdits` uses the
JSON path only (the binary wire schema can't carry `edits`), so the adapter
re-maps `"TypeError: …"` reasons back to real `TypeError`s.

## Wire/bridge notes

- `wire.rs` gained `read_dyn_opt_null_aware` (hand-added): the generated
  `read_dyn_opt` maps both `undefined` and `null` to `None`, but the source
  distinguishes them — `opts = {}` default applies to `undefined` while
  `null` throws `TypeError: Cannot read properties of null (reading
  'clientTool')`. Reapply after `rust-anything refresh`.
- `index.cjs` `specs` gained a `dedupeToolsEdits` entry (hand-added).
- `rust-anything build` fails env-wide; `.node` via `cargo build --release`
  + DLL copy.

## Verification

- `rust-anything diff`: 233/233 recorded cases (2 throws), including
  hand-written `inputs.jsonl` covering all three DEDUP_RULES, client
  variants, DeepSeek model forms, name coercions, and message shapes.
- Edits replay verified side-by-side against the JS original on a
  multi-block `tool_result` corpus (identical mutations).
- `cargo fmt`, `clippy -D warnings`, `cargo test` — clean.
- `rust-anything gate`: all checks pass except `build` (known env bug).
- Repo test `tests/unit/tool-deduper.test.js`: 11/11 pass (incl. the
  `toBe` reference-identity assertions handled by the adapter shortcut).
- JS module is now adapter-only; no JS fallback remains.
