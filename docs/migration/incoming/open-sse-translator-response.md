# open-sse-translator-response — open-sse/translator/response/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/response/` (10 files, 13 exports) | behavioral-spec/04-core-engine/* | local | yes | per-crate diffs all N/N, gates pass | RUST_PASS (already) |

Notes: Assigned to agent-17; verified every file in the unit is already
covered by an existing crate before bridging — no work performed.

File → crate coverage (all RUST_PASS per module-status.md):
- claude-to-openai.js → `rust/claude-to-openai` (diff 327/327, line 273)
- commandcode-to-openai.js → `rust/commandcode-to-openai` (diff 210/210, line 263)
- cursor-to-openai.js → `rust/cursor-to-openai` (diff 272/272, line 259)
- gemini-to-openai.js → `rust/gemini-to-openai` (diff 210/210, line 262)
- kiro-to-claude.js → `rust/kiro-to-claude-response` (diff 259/259, line 275)
- kiro-to-openai.js → `rust/kiro-to-openai` (diff 303/303, line 264)
- ollama-to-openai.js → `rust/ollama-to-openai` (diff 299/299, line 261)
- openai-responses.js → `rust/openai-responses-response` (diff 481/481, line 278)
- openai-to-antigravity.js → `rust/openai-to-antigravity` (diff 212/212, line 260)
- openai-to-claude.js → `rust/openai-to-claude-response` (diff 333/333, line 274)

All use the staged (chunk,state,{now})→{response,state} contract; Map/Set
state via $map/$set markers; array/Map/Set/Date state + wire-unencodable
args delegate to .orig. register() side-effects stay in JS wrappers.
