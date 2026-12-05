# open-sse-translator-request — open-sse/translator/request/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/` (12 files, 16 exports) | behavioral-spec/04-core-engine | local | yes (per-file crates) | per-crate diffs | RUST_PASS (coverage complete) |

Notes: Coverage-map fragment — every file in the unit already has a
crate; verified against `rust/*/rust-anything.json` unit fields. No new
work needed.

| File | Crate |
|---|---|
| `antigravity-to-openai.js` | `rust/antigravity-to-openai-request` |
| `claude-to-kiro.js` | `rust/claude-to-kiro-request` (diff-verified per PORT_MAP) |
| `claude-to-openai.js` | `rust/claude-to-openai` |
| `gemini-to-openai.js` | `rust/gemini-to-openai-request` |
| `openai-responses.js` | `rust/openai-responses-request` |
| `openai-to-claude.js` | `rust/openai-to-claude-request` |
| `openai-to-commandcode.js` | `rust/openai-to-commandcode` |
| `openai-to-cursor.js` | `rust/openai-to-cursor-request` |
| `openai-to-gemini.js` | `rust/openai-to-gemini-request` (diff-verified) |
| `openai-to-kiro.js` | `rust/openai-to-kiro-request` (diff-verified) |
| `openai-to-ollama.js` | `rust/openai-to-ollama` |
| `openai-to-vertex.js` | `rust/openai-to-vertex` (diff-verified) |

All 12 request translators are ported. The response-side equivalents are
in `open-sse/translator/response/` → `open-sse-translator-response.md`.
