# muse-web-prompt — open-sse/executors/muse-web/prompt.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/muse-web/prompt.js` (`messageTurns`, `flattenMessages`) | behavioral-spec/04-core-engine | local | yes (adapter live — `prompt.js` delegates to `rust/muse-web-prompt/index.cjs`) | manual parity 1174/1174; fuzz 117970/120000 with documented edge divergences; fmt/clippy/test clean | PARTIAL |

Notes: Hand-built crate (no `rust-anything.json`/`cases.jsonl`) —
same manual-parity oracle pattern as `copilot-models`:
`.prompt.orig.js` backup + `parity-manual.mjs` + `fuzz-parity.mjs`.
`messageTurns`/`flattenMessages` flatten OpenAI-style message lists
into the single prompt + extracted images for the muse.ai web chat UI.
`prompt.js` already routes both exports through the native module and
propagates Rust errors — JS flattening logic is disabled.

Verification this sweep: rebuilt `muse_web_prompt_rs.node`
(`cargo build --release`; previous binary predated `src/port.rs`),
`parity-manual.mjs` 1174/1174 pass, `fuzz-parity.mjs` 117970/120000
pass in ~6s, `cargo fmt` applied (one-line drift), `cargo clippy
--all-targets -D warnings` clean, `cargo test` clean (0 unit tests).

Known edge divergences (all 2030 fuzz fails fall in these classes —
verified by sampling the capped FAIL output; unreachable via real
JSON/API inputs):
- Lone surrogates: `content_to_text`/`js_to_string` go through
  `units_to_string = String::from_utf16_lossy` (port.rs:54-56), so a
  `\uD800`-class code unit becomes U+FFFD in the flattened text. The
  port comments claim end-to-end `$utf16` preservation, but the final
  `String` return type cannot hold lone surrogates — a real (if
  practically unreachable) fidelity gap vs. the stated intent.
- `$date` → `Date.prototype.toString()`: the wire marker only carries
  the ISO payload; V8's locale/`TZ`-dependent `toString`
  ("Wed Nov 15 2023 05:13:20 GMT+0700 (Indochina Time)") is
  unrepresentable — same documented divergence class as
  `gemini-web-mode-selection`.
- Object identity/circularity: shared or cyclic input structures
  cannot round-trip the JSON wire (norm `[Circular]` vs duplicated
  value) — same class documented for `openai-to-gemini-request`.

Status PARTIAL (not RUST_PASS): curated parity is clean and the module
is already wired, but the fuzz divergence rate (~1.7%, all in
wire-unrepresentable classes except the surrogate-lossy note above)
and the absent recorded oracle mean it does not meet the
record/diff/gate bar. Follow-up candidates: carry `Vec<u16>` through
to the return boundary and emit `$utf16` markers for unwell-formed
output strings; add a `rust-anything.json` + recorded cases if the
module is ever re-bridged.
