// Deterministic inputs.jsonl for `rust-anything record` — covers all three
// ported exports plus the folded-in looksLikeVisionModel surface (exercised
// through getCapabilitiesForModel's refine path).
import { writeFileSync } from 'node:fs'

const lines = []
const push = (fn, args) => lines.push(JSON.stringify({ fn, args }))

// --- capabilitiesFromServiceKind ---
const kinds = [
  'imageToText', 'image', 'stt', 'tts', 'embedding',
  'chat', 'unknown', '', null, undefined, 0, 1, true, false,
  'toString', 'constructor', '__proto__', 'hasOwnProperty', 'valueOf',
  'IMAGE', 'ImageToText', 'vision', 'audio', 'video',
  {}, [], ['image'], { toString: 'x' }, NaN, Infinity, -0, 1.5, -3,
]
for (const k of kinds) push('capabilitiesFromServiceKind', [k])

// --- isGemini4Model ---
const geminiModels = [
  'gemini-4-pro', 'gemini-4', 'x/gemini-4.1', 'google/gemini-4-pro-preview',
  'gemini-3-pro', 'gemini-4o', 'ag/gemini-4-flash', 'notgemini-4x',
  'GEMINI-4-PRO', 'gemini-45', 'a/gemini-4', 'gemini-4.', 'gemini-4-x',
  '', null, undefined, 0, false, 'gemini-10', '/gemini-4', 'gemini-4/',
  'my-gemini-4-model', 'gemini-4.5-pro', 'prefixgemini-4', 'GEMINI-4',
]
for (const m of geminiModels) push('isGemini4Model', [m])

// --- getCapabilitiesForModel ---
const providers = [
  null, undefined, '', 'anthropic', 'openai', 'google', 'commandcode', 'cmc',
  'github', 'kiro', 'cursor', 'toString', 'constructor', '__proto__',
  'hasOwnProperty', 'valueOf', 'COMMAN DCODE', 'CommandCode', 'CMD',
  0, 1, true, false, {}, [], 'zai', 'minimax', 'deepseek', 'qwen',
]
const models = [
  null, undefined, '', 'claude-opus-4-7', 'anthropic/claude-opus-4-7',
  'claude-sonnet-4-6', 'gpt-5', 'o3', 'gemini-2.5-pro', 'gemini-4-pro',
  'deepseek-v4-pro', 'deepseek/deepseek-v4-pro', 'glm-4.6v', 'qwen3-vl-plus',
  'minimax-m2.5', 'grok-4', 'llama-3.3-70b', 'mistral-large', 'commandcode/x',
  'unknown-model-xyz', 'sensenova-6.8-flash-lite', 'vendor/sensenova-6.8-flash-lite',
  'toString', 'constructor', '__proto__', 'hasOwnProperty', 'valueOf',
  'claude-fable-5-2', 'claude-haiku-5-5', 'kimi-k2', 'step-3.5-flash',
  'poolside/laguna-s-2.1-free', 'meituan/longcat-2.0:free',
  0, 1, true, false, {}, [], 'a/b/c', '/', 'x/', '/y',
]
for (const p of providers) {
  for (const m of models) push('getCapabilitiesForModel', [p, m])
}
// a few targeted combos
for (const [p, m] of [
  ['commandcode', 'deepseek/deepseek-v4-pro'],
  ['commandcode', 'zai-org/glm-5.3'],
  ['commandcode', 'unknown-x'],
  ['cmc', 'minimaxai/minimax-m2.7'],
  ['commandcode', 'claude-opus-4-7'],
  ['github', 'claude-sonnet-4.6'],
  ['anthropic', 'claude-opus-4-7'],
  ['openai', 'gpt-5'],
  [null, 'qwen3-vl-plus'],
  [null, 'text-only-model'],
  ['kiro', 'claude-sonnet-5'],
]) push('getCapabilitiesForModel', [p, m])

writeFileSync(new URL('./inputs.jsonl', import.meta.url), lines.join('\n') + '\n')
console.log('wrote', lines.length, 'cases')
