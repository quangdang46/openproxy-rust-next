// Generate inputs-thinking.jsonl: applyThinking cases with a 6th `deps` arg
// ({caps, supportedLevels, transportFmt, providerFmt}) computed from the real
// capability/provider tables. The JS original ignores arg6; the Rust port
// uses it — so recorded diff cases exercise the full mutation surface.
import { writeFileSync } from "node:fs";
import { parseSuffix } from "./open-sse/translator/concerns/thinkingUnified.js";
import { getCapabilitiesForModel } from "./open-sse/providers/capabilities.js";
import { getThinkingLevels } from "./open-sse/providers/thinkingLevels.js";
import { PROVIDERS } from "./open-sse/providers/index.js";

function depsFor(targetFormat, model, provider) {
  const { cleanModel } = parseSuffix(model);
  const caps = getCapabilitiesForModel(provider, cleanModel);
  const supportedLevels = getThinkingLevels(provider, cleanModel);
  const providerRec = provider ? PROVIDERS[provider] : null;
  const transportFmt =
    providerRec?.transports?.find((t) => t.format === targetFormat)?.thinkingFormat ?? null;
  const providerFmt = providerRec?.thinkingFormat ?? null;
  return { caps, supportedLevels, transportFmt, providerFmt };
}

const combos = [
  // [targetFormat, model, provider]
  ["openai", "gpt-5", "openai"], ["openai", "gpt-5.1", null], ["openai", "o3", "openai"],
  ["openai-responses", "gpt-5", "openai"], ["openai-responses", "gpt-5", "openai-compatible-vllm"],
  ["codex", "gpt-5", "codex"], ["openai-response", "gpt-5.6", null],
  ["claude", "claude-opus-4-5", "anthropic"], ["claude", "claude-sonnet-4-5", "claude"],
  ["claude", "claude-opus-4-1", null],
  ["gemini", "gemini-2.5-pro", "gemini"], ["gemini", "gemini-3-pro", "google"],
  ["gemini-cli", "gemini-2.5-flash", "gemini-cli"], ["vertex", "gemini-2.5-pro", "vertex"],
  ["antigravity", "gemini-3-pro", "antigravity"],
  ["kiro", "claude-sonnet-4-5", "kiro"], ["kiro", "gpt-5", "kiro"],
  ["commandcode", "glm-5", "commandcode"], ["commandcode", "deepseek-v4", "cmc"],
  ["openai", "deepseek-chat", "deepseek"], ["openai", "deepseek-reasoner", "deepseek"],
  ["openai", "kimi-k2", "kimi"], ["openai", "kimi-k2-thinking", "moonshot"],
  ["openai", "glm-4.6", "zai"], ["openai", "glm-5", "glm"],
  ["openai", "qwen3-max", "qwen"], ["openai", "qwen3-coder", "alibaba"],
  ["openai", "MiniMax-M2", "minimax"], ["openai", "MiniMax-M3", "minimax-code"],
  ["openai", "hunyuan-t1", "hunyuan"], ["openai", "tencent-hunyuan", "tencent"],
  ["openai", "step-3", "step"], ["openai", "stepfun-3", "stepfun"],
  ["openai", "meituan/longcat-2.0:free", "nous"], ["openai", "stepfun/step-5-preview:free", "nous"],
  ["openai", "auto-model", "tokenrouter"],
  ["openai", "gpt-5(high)", "openai"], ["openai", "gpt-5(8192)", null],
  ["openai", "gpt-5(none)", "openai"], ["openai", "gpt-5(auto)", null],
  ["claude", "claude-sonnet-4-5(low)", "anthropic"], ["gemini", "gemini-2.5-pro(4096)", "gemini"],
  ["openai", "deepseek-chat(none)", "deepseek"], ["openai", "kimi-k2(xhigh)", "kimi"],
  ["openai", "glm-5(ultra)", "zai"], ["bogus-fmt", "gpt-5", null],
  ["openai", "unknown-model", null], ["openai", "unknown-model", "openai"],
  ["openai", "gpt-oss-120b", "nous"], ["openai", "gpt-oss-120b", null],
];

const bodies = [
  {},
  { reasoning_effort: "high" },
  { reasoning_effort: "max", reasoning: { effort: "low", summary: "auto", extra: 1 } },
  { reasoning: { effort: "xhigh" } },
  { thinking: { type: "enabled", budget_tokens: 5000, display: "summarized" } },
  { thinking: { type: "disabled" } },
  { thinking: { type: "adaptive", display: "omitted" } },
  { output_config: { effort: "high" } },
  { enable_thinking: true, thinking_budget: 2048 },
  { enable_thinking: false },
  { thinkingConfig: { thinkingBudget: 1024, includeThoughts: true } },
  { generationConfig: { maxOutputTokens: 100, thinkingConfig: { thinkingLevel: "low" } } },
  { generationConfig: { thinkingConfig: { thinkingBudget: -1 } } },
  { request: { generationConfig: { thinkingConfig: { includeThoughts: true }, maxOutputTokens: 50000 } } },
  { params: { reasoning_effort: "low", thinking: { type: "enabled" }, other: 1 }, temperature: 0.7 },
  { messages: [{ role: "user", content: "hi" }], max_tokens: 100 },
  { reasoning_effort: "none", thinking: { type: "enabled", budget_tokens: 999 }, thinking_budget: 10 },
];

const intents = [
  null,
  { mode: "none" },
  { mode: "auto" },
  { mode: "level", level: "ultra" },
  { mode: "budget", budget: 4096 },
  { mode: "level", level: "low", display: "summarized" },
];

const lines = [];
for (const [targetFormat, model, provider] of combos) {
  let deps;
  try {
    deps = depsFor(targetFormat, model, provider);
  } catch {
    continue; // exotic model — caps lookup throws; covered by parity run
  }
  for (const body of bodies) {
    for (const intent of intents) {
      lines.push(JSON.stringify({
        fn: "applyThinking",
        args: [targetFormat, model, body, provider, intent, deps],
      }));
    }
  }
}
writeFileSync("../../rust/translator-concerns/inputs-thinking.jsonl", lines.join("\n") + "\n");
console.log("wrote", lines.length, "cases");
