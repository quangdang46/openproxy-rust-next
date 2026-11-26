// Parity: .thinkingLevels.orig.js vs thinkingLevels.js adapter.
// Both resolve caps through the same ported capabilities module, so this
// isolates the thinking-levels logic itself.
import assert from 'node:assert/strict'

const orig = await import('../../js/9router/open-sse/providers/.thinkingLevels.orig.js')
const adapter = await import('../../js/9router/open-sse/providers/thinkingLevels.js')

let pass = 0, fail = 0
const fails = []
function norm(v) {
  if (typeof v === 'function') return { $function: v.name || '' }
  if (v === undefined) return '<<undef>>'
  if (v instanceof Date) return v.toISOString()
  if (Buffer.isBuffer(v)) return { $buffer: Array.from(v) }
  if (v instanceof Uint8Array) return { $bytes: Array.from(v) }
  if (v instanceof Map) return { $map: [...v] }
  if (v instanceof Set) return { $set: [...v] }
  if (Array.isArray(v)) return v.map(norm)
  if (v !== null && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, norm(x)]))
  return v
}
function outcome(fn, ...args) {
  try { return { ok: true, value: norm(fn(...args)) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function eq(a, b) { try { assert.deepStrictEqual(a, b); return true } catch { return false } }
function check(p, m) {
  const got = outcome(adapter.getThinkingLevels, p, m)
  const want = outcome(orig.getThinkingLevels, p, m)
  if (eq(got, want)) pass++
  else { fail++; if (fails.length < 40) fails.push({ p: JSON.stringify(p)?.slice(0,80), m: JSON.stringify(m)?.slice(0,80), got: JSON.stringify(got)?.slice(0,200), want: JSON.stringify(want)?.slice(0,200) }) }
}

const providers = [
  null, undefined, '', 'anthropic', 'openai', 'google', 'commandcode', 'cmc',
  'github', 'kiro', 'cursor', 'codex', 'Codex', 'CODEX', 'opencode',
  'opencode-go', 'ocz', 'ocg', 'oc', 'codebuddy-cn', 'codebuddy-intl',
  'minimax-code', 'minimax-code-global', 'deepseek', 'zai', 'qwen', 'kimi',
  'hunyuan', 'step', 'nous', 'mimo', 'openai-compatible-foo',
  'openai-compatible-', 'toString', 'constructor', '__proto__',
  'hasOwnProperty', 'valueOf', 'COMMAN', 'x', 0, 1, true, false, {}, [],
]
const models = [
  null, undefined, '', 'claude-opus-4-7', 'claude-sonnet-4-6', 'claude-opus-4.6',
  'claude-sonnet-4-5', 'claude-haiku-5-5', 'claude-fable-5-2', 'claude-opus-5-5',
  'claude-sonnet-5-5', 'gpt-5', 'gpt-5.6-sol', 'gpt-5.6-terra', 'gpt-5.6-luna',
  'gpt-6-astra', 'gpt-6-sol', 'gpt-6-luna', 'o3', 'codex-mini',
  'gemini-2.5-pro', 'gemini-4-pro', 'gemini-4.1', 'gemini-3-pro',
  'deepseek-v4-pro', 'deepseek-v4.1-flash', 'deepseek-v4.1-flash-free',
  'deepseek/deepseek-v4-pro', 'glm-4.6v', 'glm-5.3', 'glm-5.3-flash', 'glm-5.2',
  'qwen3-vl-plus', 'qwen3-max', 'minimax-m2.5', 'MiniMax-M3.1-flash', 'MiniMax-M3',
  'MiniMax-M3.1', 'mimo-v2.6-pro', 'mimo-v2.5-pro', 'kimi-k2.8-preview', 'hy3',
  'hy4-preview', 'grok-4', 'llama-3.3-70b', 'unknown-model-xyz', 'text-only-model',
  'model(with-suffix)', 'model (high) ', 'a(b(c))', '(x)', '()', '( )', '(a)  ',
  'x (y) z', 'claude-sonnet-4.5 (high)', 'toString', 'constructor',
  '__proto__', 'hasOwnProperty', 'valueOf', 'call', 'apply', 'bind',
  0, 1, true, false, {}, [], 'a/b/c', '/', 'x/', '💥',
]
for (const p of providers) for (const m of models) check(p, m)

// Catalog-source interaction (caps resolved through ported capabilities).
globalThis.__9rCatalogSource = {
  getModalities: (p, m) => (p === 'gw' && m === 'laguna-9-preview' ? { vision: true } : null),
  getLimits: () => null,
}
for (const [p, m] of [['gw','laguna-9-preview'],['anthropic','claude-opus-4-7'],['codex','gpt-6-astra'],['kiro','claude-sonnet-5'],['x','mimo-v2.6-pro']]) check(p, m)
globalThis.__9rCatalogSource = null

console.log(`${pass}/${pass + fail} parity checks passed`)
for (const f of fails) console.log('FAIL', JSON.stringify(f))
process.exit(fail ? 1 : 0)
