import { FORMATS } from "../../translator/formats.js";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustProviderModels = require("../../../../../rust/provider-models/index.cjs");

// Codex auto-generates a "-review" variant for each llm model (review quota family)
export const CODEX_REVIEW_SUFFIX = "-review";

// Rust port: rust/provider-models (`open-sse/providers/models/` unit). The JS
// body is disabled; Rust errors propagate.
export function withCodexReviewModels(models) {
  return rustProviderModels.withCodexReviewModels(models);
}

// Rust port: rust/provider-models. The JS body is disabled; Rust errors propagate.
export function isMuseSparkModel(modelId) {
  return rustProviderModels.isMuseSparkModel(modelId);
}

// "model(level)" is a 9router thinking override; strip before matching.
// Accepts both bare ids ("deepseek-v4-pro(max)") and provider-prefixed ones.
// Rust port: rust/provider-models. The JS body is disabled; Rust errors propagate.
export function isDeepSeekModel(modelId) {
  return rustProviderModels.isDeepSeekModel(modelId);
}

// OpenCode Zen free-tier ids all carry the "-free" suffix (e.g.
// "mimo-v2.6-flash-free", "muse-spark-1.3-contributor-free"). Upstream gates
// these behind the attested free-tier identity even on the keyed lane, so the
// executor must detect them to switch auth instead of hardcoding a model list.
// Rust port: rust/provider-models. The JS body is disabled; Rust errors propagate.
export function isOpencodeFreeTierModel(modelId) {
  return rustProviderModels.isOpencodeFreeTierModel(modelId);
}

// Endpoint families for OpenCode models outside the curated registry (modelsFetcher /
// passthrough ids) — regex keeps auto-fetched models on the right endpoint:
// /responses (gpt/grok/muse-spark), /messages (minimax/qwen), /chat/completions (rest).
// Curated registry entries always win; this is the unknown-id fallback only.
const OPENCODE_FAMILIES = [
  { match: /^(grok|gpt|muse[-_]?spark)/i, supportedFormats: [FORMATS.OPENAI_RESPONSES], targetFormat: FORMATS.OPENAI_RESPONSES },
  { match: /^deepseek-v4-(pro|flash)/, supportedFormats: [FORMATS.OPENAI, FORMATS.CLAUDE, FORMATS.OPENAI_RESPONSES] },
  { match: /^(minimax|qwen)/, supportedFormats: [FORMATS.OPENAI, FORMATS.CLAUDE] },
  { match: /^claude-/i, supportedFormats: [FORMATS.CLAUDE] },
];

// Rust port: rust/provider-models. The JS body is disabled; Rust errors propagate.
export function opencodeFamilyFormats(modelId) {
  return rustProviderModels.opencodeFamilyFormats(modelId);
}
