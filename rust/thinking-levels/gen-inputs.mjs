// Deterministic inputs.jsonl for `rust-anything record`.
import { writeFileSync } from 'node:fs'

const lines = []
const push = (fn, args) => lines.push(JSON.stringify({ fn, args }))

const providers = [
  null, undefined, '', 'anthropic', 'openai', 'google', 'commandcode', 'cmc',
  'github', 'kiro', 'cursor', 'codex', 'opencode', 'opencode-go', 'ocz',
  'codebuddy-cn', 'codebuddy-intl', 'minimax-code', 'minimax-code-global',
  'deepseek', 'zai', 'qwen', 'kimi', 'hunyuan', 'step', 'nous', 'mimo',
  'openai-compatible-foo', 'openai-compatible-', 'toString', 'constructor',
  '__proto__', 'hasOwnProperty', 'valueOf', 'COMMAN', 'Codex', 'CODEX',
  0, 1, true, false, {}, [], 'x',
]
const models = [
  null, undefined, '', 'claude-opus-4-7', 'claude-sonnet-4-6', 'claude-opus-4.6',
  'claude-sonnet-4-5', 'claude-haiku-5-5', 'claude-fable-5-2',
  'gpt-5', 'gpt-5.6-sol', 'gpt-5.6-terra', 'gpt-5.6-luna', 'gpt-6-astra',
  'gpt-6-sol', 'gpt-6-luna', 'o3', 'codex-mini',
  'gemini-2.5-pro', 'gemini-4-pro', 'gemini-4.1', 'gemini-3-pro',
  'deepseek-v4-pro', 'deepseek-v4.1-flash', 'deepseek-v4.1-flash-free',
  'deepseek/deepseek-v4-pro', 'glm-4.6v', 'glm-5.3', 'glm-5.3-flash', 'glm-5.2',
  'qwen3-vl-plus', 'qwen3-max', 'minimax-m2.5', 'MiniMax-M3.1-flash', 'MiniMax-M3',
  'mimo-v2.6-pro', 'mimo-v2.5-pro', 'kimi-k2.8-preview', 'hy3', 'hy4-preview',
  'grok-4', 'llama-3.3-70b', 'unknown-model-xyz', 'text-only-model',
  'model(with-suffix)', 'model (high) ', 'a(b(c))', '(x)', '()', '( )',
  'toString', 'constructor', '__proto__', 'hasOwnProperty', 'valueOf',
  0, 1, true, false, {}, [], 'a/b/c', '/', 'x/',
]
for (const p of providers) {
  for (const m of models) push('getThinkingLevels', [p, m])
}

writeFileSync(new URL('./inputs.jsonl', import.meta.url), lines.join('\n') + '\n')
console.log('wrote', lines.length, 'cases')
