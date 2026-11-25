// Unified thinking normalization: extract client intent → apply provider-native format.
// Config-driven: thinking format/limits come from capabilities.js + registry transport,
// never hardcoded per-model here. See .docs/thinking/plan.md MATRIX VI-A.

import { getCapabilitiesForModel } from "../../providers/capabilities.js";
import { getThinkingLevels } from "../../providers/thinkingLevels.js";
import { PROVIDERS } from "../../providers/index.js";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustConcerns = require("../../../../../rust/translator-concerns/index.cjs");

// Strip a trailing thinking suffix "model(value)" → "model" (no-op when absent).
// Ported to Rust (rust/translator-concerns).
export function stripThinkingSuffix(...args) {
  return rustConcerns.stripThinkingSuffix(...args);
}

// Parse model-name suffix "model(value)" → { cleanModel, override }.
// value: level name (high) | number (8192) | auto | none. null override when absent.
// Ported to Rust (rust/translator-concerns).
export function parseSuffix(...args) {
  return rustConcerns.parseSuffix(...args);
}

// Extract unified thinking intent from a request body (post-translation, mixed shapes).
// Returns { mode, budget?, level? } or null when no thinking intent present.
// Ported to Rust (rust/translator-concerns).
export function extractThinking(...args) {
  return rustConcerns.extractThinking(...args);
}

// Capture thinking intent from a body before format translation strips it.
// Besides the effort, records whether an OpenAI-shaped client wants the thinking
// text itself: Claude returns it only with thinking.display "summarized", a field
// OpenAI has no equivalent for, so the intent cannot survive translation on its own.
// Ported to Rust (rust/translator-concerns).
export function captureThinking(...args) {
  return rustConcerns.captureThinking(...args);
}

const { applyThinkingEdits } = rustConcerns;

// Replay the ordered edits the Rust port recorded instead of mutating `body`
// across the bridge (same pattern as paramSupport.js).
function replayEdits(body, edits) {
  for (const e of edits) {
    let o = body;
    for (let k = 0; k < e.path.length - 1; k++) o = o[e.path[k]];
    const key = e.path[e.path.length - 1];
    if (e.op === "delete") {
      delete o[key];
      continue;
    }
    o[key] = e.value;
  }
}

// Public entry: normalize thinking for the resolved target format.
// Mutates and returns body. No-op when model has no reasoning capability.
// `intent` is a pre-captured config (from captureThinking on the original body);
// falls back to extracting from the current body when omitted.
//
// Ported to Rust (rust/translator-concerns): applyThinkingEdits. The
// capability/provider-table reads (getCapabilitiesForModel, getThinkingLevels,
// PROVIDERS transports/thinkingFormat) stay in JS — the ported core receives
// them via `deps` — and the in-place mutation crosses the bridge as replayable
// edits.
export function applyThinking(targetFormat, model, body, provider = null, intent = undefined) {
  if (!body || typeof body !== "object") return body;

  const { cleanModel } = rustConcerns.parseSuffix(model);
  const caps = getCapabilitiesForModel(provider, cleanModel);
  const supportedLevels = getThinkingLevels(provider, cleanModel);
  const providerRec = provider ? PROVIDERS[provider] : null;
  const transportFmt =
    providerRec?.transports?.find((t) => t.format === targetFormat)?.thinkingFormat ?? null;
  const providerFmt = providerRec?.thinkingFormat ?? null;

  const res = applyThinkingEdits(targetFormat, model, body, provider, intent ?? null, {
    caps,
    supportedLevels,
    transportFmt,
    providerFmt,
  });
  replayEdits(body, res.edits);
  return body;
}
