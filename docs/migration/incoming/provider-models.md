# provider-models — open-sse/providers/models/ (re-verified)

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/providers/models/` (all 13 exports) | behavioral-spec/04-core-engine | local | yes (already enabled) | diff 156/156 re-recorded (CRLF stale fingerprint), module-status.md row | RUST_PASS |

Notes: Triage-sweep re-verification (already RUST_PASS per
module-status.md; `providers-models.md` already records the skip).
`unimplemented!()` hits in port.rs are doc-comment text only.
Constants (`NAME_PATTERNS`, `MODEL_DEFAULTS`, `OPENCODE_FAMILIES`,
`CODEX_REVIEW_SUFFIX`) remain JS data; `opencodeFamilyFormats`'s
`match` RegExp emits `{}` over the JSON wire (documented in
module-status.md — consumers only read `supportedFormats`/
`targetFormat`). Re-recorded 156 cases, diff 156/156.
