# grok-web-tools — open-sse/executors/grok-web-tools.js (real-API conversion, pure-string half)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/grok-web-tools.js` (2 of 7 exports converted; 5 registry/tool-call builders stay JS) | behavioral-spec/04-core-engine/grok-web-tools | local | yes (already enabled) | unit 4/4, recorded 30/1812 replayed 0 mismatches, `napi-compat` build + `.node` verified | RUST_PASS (converted surface) |

## What was converted (real-crate-migration.md §2/§6/§6a)

Pure string→typed API, no `serde_json::Value`, no NAPI in the default
build:

- `has_open_tool_call_markup(&str) -> bool` — the
  `/<tool(?:_call)?$|<tool_call[^>]*$/` streaming regex plus the
  `<tool_call>`-without-`</tool_call>` includes fallback.
- `strip_client_tool_manifest(&str) -> String` — excises the first
  `CLIENT_TOOLS: ` block (up to the next literal `\n\n` or end of text)
  and trims with the **exact JS `trim` whitespace set** — U+FEFF
  included, U+0085 NEL deliberately excluded (Rust
  `char::is_whitespace` would wrongly strip it).

## Documented remainder (stays scaffold/JS)

`buildToolRegistry`, `buildClientToolManifest`, `buildGrokMessage`,
`mapNativeToolCard`, `parseClientToolCallMarkup` — all take/return
arbitrary JSON registry shapes (`toolsByName`, `executedToolKeys`, …)
and two of them fall back to `crypto.randomUUID()` (the nondeterministic
`$randcall` marker path). A typed registry schema is a separate design
task; the 2 679-line `port.rs` JS-semantics engine stays compiled under
`napi-compat` only.

## Recorded corpus

1 812 cases; **30 replayed, 0 mismatches, 1 782 skipped** — the five
unconverted exports (~1 750 cases), non-string `ToString`/truthiness
coercion args, and recorded JS throws. The replayable subset is the
string-arg portion of the 61 cases belonging to the two converted
exports.

## Divergences (documented in `src/lib.rs`)

- `&str` input vs JS `ToString` coercion; JS TypeError paths
  (`text.includes is not a function` on `null`) unrepresentable.
- UTF-16-unit vs UTF-8-scalar matching is exact here (all needles are
  ASCII); lone surrogates cannot occur in `&str`.

`grok_web_tools_rs.node` rebuilt under `napi-compat` and verified via
`index.cjs` (`hasOpenToolCallMarkup('<tool_call')` → `true`,
`stripClientToolManifest` round-trip).
