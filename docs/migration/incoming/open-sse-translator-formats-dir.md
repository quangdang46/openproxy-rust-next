# open-sse-translator-formats-dir — open-sse/translator/formats/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/formats/` (5 files, 24 exports) | behavioral-spec/04-core-engine | local | yes (per-file crates) | per-crate diffs (see notes) | PARTIAL |

Notes: Coverage-map fragment — the unit's logic is already ported
per-file; only `gemini.js` remains uncovered.

| File | Crate | Status |
|---|---|---|
| `claude.js` | `rust/claude-format` | ported (7 exports) |
| `maxTokens.js` | `rust/max-tokens` | ported (1 export) |
| `openai.js` | `rust/openai-format` | ported (1 export) |
| `responsesApi.js` | `rust/responsesapi-rs` | ported (5 exports) |
| `gemini.js` | — | UNCOVERED |

`gemini.js` (~570+ lines, exports incl. `UNSUPPORTED_SCHEMA_CONSTRAINTS`,
`DEFAULT_SAFETY_SETTINGS`, `convertOpenAIContentToParts`,
`extractTextContent`, `tryParseJSON`, `generateRequestId`,
`generateSessionId`, `generateProjectId`, `cleanJSONSchemaForAntigravity`,
`sanitizeFunctionResponsePayload`, `normalizeGeminiContents` — lines
8-565+) is mostly pure schema/content transforms but mixes in
nondeterministic ID generators (`generateRequestId`/`SessionId`/
`ProjectId`, lines 139-149 — likely crypto/uuid) and imports
`providers/capabilities.js` (`isGemini4Model`). Candidate for a future
per-file bridge (`gemini-format`); the pure helpers are portable, the ID
generators would go js_only or take an entropy arg per the `web-tools`
precedent. NOT ported in this pass — follow-up unit.

Do NOT confuse with `open-sse/translator/formats.js` (the `FORMATS`
registry file) → `rust/translator-formats`, already RUST_PASS
(`docs/migration/incoming/translator-formats.md`).
