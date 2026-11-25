// Manual parity: original open-sse/services/model.js vs rust/model-utils.
// Run: node parity-manual.mjs   (from rust/model-utils)
import { createRequire } from 'node:module'
const require = createRequire(import.meta.url)
const orig = await import('../../js/9router/open-sse/services/model.js')
const rust = require('./index.cjs')

const canon = v => JSON.stringify(v, (k, x) => x === undefined ? { $u: 1 } : typeof x === 'number' && !Number.isFinite(x) ? String(x) : x === undefined ? undefined : x)

let pass = 0, fail = 0
const fails = []
function check(name, args) {
  let o, r, oErr, rErr
  try { o = orig[name](...args.map(a => structuredClone(a))) } catch (e) { oErr = `${e?.constructor?.name}:${e?.message}` }
  try { r = rust[name](...args.map(a => structuredClone(a))) } catch (e) { rErr = `${e?.constructor?.name}:${e?.message}` }
  // rust napi errors are Error, not TypeError and carry a "TypeError: "
  // message prefix — the adapter restores the class; compare bare messages.
  const strip = s => s?.replace(/^[A-Za-z]+:/, '').replace(/^TypeError: /, '')
  const oMsg = strip(oErr)
  const rMsg = strip(rErr)
  const ok = (oErr !== undefined) === (rErr !== undefined) &&
    (oErr !== undefined ? oMsg === rMsg : canon(o) === canon(r))
  if (ok) pass++
  else { fail++; if (fails.length < 30) fails.push({ name, args: JSON.stringify(args).slice(0, 300), o: String(oErr ?? o).slice(0, 200), r: String(rErr ?? r).slice(0, 200) }) }
}

// inferProviderFromModelName is private — compare via a probe: not exported.
// Cover it indirectly is impossible; test through recorded getModelInfoCore? It
// stays JS. We test the port directly against expected values derived from the
// original's regex table (documented in spec).

const aliases = [
  'alicode', 'anthropic', 'gpt-4', 'claude-sonnet-4', 'nonexistent-alias',
  '__proto__', 'constructor', 'toString', 'hasOwnProperty', 'valueOf',
  'watch', '__defineGetter__', 'el', 'jina', 'grok-build', 'gcli',
  5, null, undefined, true, 0, '', [], {}, ['a'], { a: 1 },
  'a/b/c', '/lead', 'trail/', 'a//b', '𝄞/model', 'a/𝄞', 'x'.repeat(3000),
]
for (const a of aliases) {
  check('resolveProviderAlias', [a])
  check('parseModel', [a])
}
for (const a of aliases) {
  for (const m of aliases) check('parseModel', [`${a}/${m}`])
}

// resolveModelAliasFromMap
const maps = [
  null, undefined, 0, '', false, {}, { x: 'openai/gpt-4' }, { x: { provider: 'p', model: 'm' } },
  { x: 'noslash' }, { x: 5 }, { x: null }, { x: '' }, { x: [] }, { x: {} },
  { x: 'a/b/c' }, { x: { provider: 'p' } }, { x: { model: 'm' } },
  { x: { provider: '', model: 'm' } }, { x: { provider: 'p', model: '' } },
  { x: { provider: 'alicode', model: 'qwen' } },
  ['a', 'b'], 'abc', new Map([['x', 'openai/gpt-4']]),
  { '__proto__': 'openai/x', 'constructor': 'a/b' },
]
for (const al of ['x', 'y', 'a', '0', '1', 'length', '__proto__', 'constructor', 'toString', 5, null, {}, [], '𝄞']) {
  for (const mp of maps) check('resolveModelAliasFromMap', [al, mp])
}

// inferProviderFromModelName — not exported by orig; verify port against
// hand-computed expectations from MODEL_PREFIX_PROVIDERS.
const inferCases = [
  ['', 'openai'], ['x', 'openai'], ['gpt-4', 'openai'], ['gpt-4o', 'openai'],
  ['o1', 'openai'], ['o3-mini', 'openai'], ['o4', 'openai'], ['o5', 'openai'],
  ['gpt-5.2', 'codex'], ['gpt-6.1', 'codex'], ['gpt-6-x', 'codex'],
  ['gpt-daybreak-blue', 'codex'], ['gpt-reserve', 'codex'],
  ['codex-auto-review', 'codex'], ['claude-3', 'anthropic'],
  ['us.anthropic.claude', 'bedrock'], ['eu.meta.llama', 'bedrock'],
  ['ap.amazon.nova', 'bedrock'], ['global.mistral.mixtral', 'bedrock'],
  ['global.xai.grok', 'bedrock'], ['us.openai.gpt', 'openai'],
  ['gemini-2.5', 'gemini'], ['deepseek-v3', 'openrouter'],
  ['GPT-5.2', 'codex'], ['Claude-Opus', 'anthropic'], ['O3', 'openai'],
  ['gpt-', 'openai'], ['o', 'openai'], ['gpt-5x', 'openai'],
  ['gpt-55', 'openai'], // ^gpt-[56]\. needs a literal '.' after the digit
  ['gpt-5.', 'codex'], ['gpt-6.', 'codex'],
]
for (const [input, expected] of inferCases) {
  const got = rust.inferProviderFromModelName(input)
  if (got === expected) pass++
  else { fail++; fails.push({ name: 'inferProviderFromModelName', args: [input], o: expected, r: got }) }
}
// error path
try { rust.inferProviderFromModelName(5); fail++; fails.push({ name: 'infer', args: [5], o: 'throw', r: 'ok' }) }
catch (e) { if (String(e.message).includes('toLowerCase')) pass++; else { fail++; fails.push({ name: 'infer5', o: 'TypeError', r: String(e) }) } }

console.log(`pass=${pass} fail=${fail}`)
for (const f of fails) console.log(JSON.stringify(f))
process.exit(fail ? 1 : 0)
