# open-sse-translator — open-sse/translator/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/` (5 files, 26 exports) | behavioral-spec/04-core-engine | local | yes (per-file crates) | per-crate diffs | PARTIAL |

Notes: Coverage-map fragment. 4 of 5 files have crates; `index.js` (the
registry/entry) stays JS — it holds mutable module state.

| File | Crate | Status |
|---|---|---|
| `formats.js` | `rust/translator-formats` | RUST_PASS (diff 88/88) — `detectFormatByEndpoint` |
| `deepseekWebTools.js` | `rust/deepseekwebtools-rs` | ported (3 exports) |
| `webTools.js` | `rust/web-tools` | ported (9/10; `getToolNonce` js_only — WeakMap+Math.random) |
| `deepseekWebToolBinding.js` | `rust/deepseek-web-tool-binding` | RUST_PASS this pass — 3 ported / 3 js_only (Ajv+nonce), diff 113/113, gate pass |
| `index.js` | — | js_only (mutable registry state) |

`index.js` (343 lines): exports `register`, `translateRequest`,
`translateResponse`, `needsTranslation`, `initState`, `initTranslators`
(lines 22-317). `register` mutates a module-level translator map
(self-registration side effect per open-sse/AGENTS.md) and
`translateRequest`/`translateResponse` orchestrate across all registered
translators with `reqLogger`/credentials/connectionId context — mutable
module state + orchestration cannot cross the bridge. Stays JS as the
composition root; all per-format logic it dispatches to is already ported
in `translator/request/`, `translator/response/`, `translator/formats/`,
`translator/concerns/` crates.

Sub-units already assessed: `translator/schema/` (constants, not
bridgeable — `translator-schema.md`), `translator/concerns/` →
`rust/translator-concerns`, `translator/formats/` →
`open-sse-translator-formats-dir.md` (gemini.js gap), `translator/request/`
→ `open-sse-translator-request.md`, `translator/response/` →
`open-sse-translator-response.md` (RUST_PASS).
