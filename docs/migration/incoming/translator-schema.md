# translator-schema — open-sse/translator/schema/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/schema/` (no exports — pure data enums) | n/a | local | no | n/a — not bridgeable | PARTIAL |

Notes: All 6 files are constant tables only (`ROLE`, `GEMINI_ROLE`,
`OPENAI_BLOCK`, `CLAUDE_BLOCK`, `COMMANDCODE_BLOCK`, `RESPONSES_ITEM`,
`VALID_OPENAI_*`, finish-reason and stream-event enums, `MODEL_FALLBACK`,
`DEFAULT_IMAGE_MIME`) — zero functions. `rust-anything bridge` refuses:
"unit exports no functions; bridge a unit with an exported function API".
Nothing to port or disable; consumers that need the values inline them
already (`rust/openai-format` `VALID_OPENAI_CONTENT_TYPES`, `rust/empty-failover`
schema constants block, `rust/tool-deduper`). Recommend the orchestrator treat
this unit as data-covered-by-consumers, same convention as `src/models/`
(`models-index.md` fragment).
