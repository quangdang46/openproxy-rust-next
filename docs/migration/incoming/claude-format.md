# claude-format — open-sse/translator/formats/claude.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/formats/claude.js` (`lastCacheableToolIndex`, `hasValidContent`, `fixToolUseOrdering`, `normalizeClaudePassthrough`, `ensureTrailingUserTurn`, `anchorClaudeCache`, `hoistToolResultImages`; `prepareClaudeRequest` js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 403/403, gate pass | RUST_PASS |

Notes: Windows fixes required:
1. **napi export collision (real bug, platform-dependent):** the
   `claudesignature-rs` dep is linked with `napi-compat`, which registers
   its own `rustAnythingWireInit`/`rustAnythingWireFlush` into this
   cdylib. Duplicate `js_name` resolution is link-order dependent — on
   Windows the dependency's init won, so this crate's thread-local WIRE
   stayed unregistered and every `*Wire` call failed with "wire buffers
   are not registered" (237/403). Fixed by renaming this crate's two
   exports to `claudeFormatWireInit`/`claudeFormatWireFlush` (lib.rs) and
   updating the call sites in index.cjs. The dep's own `*Wire` exports
   (`hasClaudeSignaturePrefixWire`, `isValidClaudeSignatureWire`) are
   unused by this unit's index.cjs. ORCHESTRATOR: any other crate that
   depends on a `napi-compat` crate may have the same latent collision
   (e.g. `openai-to-claude-request` also enables `napi-compat` on a dep —
   worth auditing).
2. Committed recording was stale → `record` run to refresh fingerprint,
   then curated cases.jsonl (403, incl. inputs.jsonl extras) restored.
3. clippy: 8 lints fixed mechanically (let-chains, merged identical
   if-branches, needless borrow) — no behavior change; diff still
   403/403, gate all-pass.
