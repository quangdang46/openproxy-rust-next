// Resolve valid thinking levels per model — drives UI level picker (suffix "model(level)").
// Reuses capabilities.js (thinkingFormat/canDisable) so this file only maps format→levels (DRY).
//
// Rust port: rust/thinking-levels. The level tables, pattern resolution and the
// kiro effort-path early return are disabled in JS; caps are resolved inside
// the N-API adapter (rust/thinking-levels/index.cjs) so the catalog source's
// lazy refine semantics and the pre-caps kiro gate keep their exact order.
// Rust errors propagate.

import rustThinkingLevels from "../../rust-runtime/thinking-levels.js"

export function getThinkingLevels(provider, model) {
  return rustThinkingLevels.getThinkingLevels(provider, model);
}
