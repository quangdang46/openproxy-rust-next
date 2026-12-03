# provider-registry-data — open-sse/providers/registry/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/providers/registry/` (0 exports — 149 `export default` data literals, all js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | record 0 cases, diff n/a, gate fail (no recorded cases — expected for data-only) | PARTIAL |

Notes: `rust-anything bridge` refuses the unit ("exports no functions") — all 148 per-provider files plus `index.js` are pure `export default` object/array literals consumed by `open-sse/providers/index.js` (itself js_only in `provider-registry`). Documented stub crate: `rust-anything.json` lists every file as js_only with the export line. Caveats for the eventual consumer port: 15 files import constants from outside the unit (`shared.js`, `config/grokCli.js`, `services/nous.js`, `config/runtimeConfig.js`, `models/helpers.js`); `searxng.js` reads `SEARXNG_URL` env; `codex.js` calls `withCodexReviewModels` (Rust delegate in `provider-models`); `index.js` wires only 147 of the 148 data files. `enable` must NOT be run — there is no function API to switch.
