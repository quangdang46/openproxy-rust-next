# image-providers — open-sse/handlers/imageProviders/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/handlers/imageProviders/` (`sizeToAspectRatio`, `isImageProvider` ported; `sleep`, `urlToBase64`, `nowSec`, `getImageAdapter` + 20 adapter objects js_only) | behavioral-spec — handlers area | local | no (pending enable) | diff 51/51 (24 generated + 27 curated); gate hung >25 min in post-record phase (same import-graph hang as `record`) — fmt/clippy/test/build/diff verified manually | RUST_PASS |

Notes: The 20 provider adapter modules (`openai.js`, `gemini.js`,
`codex.js`, the `*-web.js` scrapers, …) are default-exported objects
whose `submit`/`poll`/`fetchResult` methods do network I/O — not
function exports the bridge lists; they stay JS-side. Ported:
- `sizeToAspectRatio` (`_base.js:9`) — OpenAI `size` → aspect-ratio
  map, `"1:1"` fallback for non-strings/unknown sizes.
- `isImageProvider` (`index.js:55`) — `provider in ADAPTERS`, so
  `Object.prototype` members (`"toString"`, `"constructor"`,
  `"__proto__"`, …) return `true`; port replicates via `ADAPTER_KEYS`
  + prototype-member set (port.rs).
js_only: `sleep` (setTimeout), `urlToBase64` (fetch+Buffer), `nowSec`
(Date.now — clock), `getImageAdapter` (returns live adapter objects).

Record notes (Windows): same `node-machine-id` ESM-interop failure as
`executors-index` — solved with `record-hooks.mjs` +
`record-register.mjs` + `--node-arg "--import=file:///…"`. Default
generator produced 12 cases/function with no positive hits, so
`curated-inputs.jsonl` (27 cases: all five size mappings, unknown/
case/whitespace sizes, every adapter key incl. `uc-web`/`muse-web`,
prototype members, non-strings) was added via `--inputs`. `record`
hung post-case-write on this import graph (>40 min); killed after
`cases.jsonl` finalized — `recorded-from.json` absent, `diff` 51/51.
`rust-anything gate` hit the same hang (>25 min, killed); manual
equivalents all pass: `cargo fmt --check`, `cargo clippy
--all-targets -D warnings`, `cargo test` (0 unit tests),
`rust-anything build`, `diff` 51/51.
