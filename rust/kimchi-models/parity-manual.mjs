// Parity harness: original kimchiModels.js vs rust/kimchi-models/index.cjs.
// Compares buildKimchiModelsUrl + normalizeKimchiModel over structured inputs.
import { pathToFileURL } from 'node:url'
import { createRequire } from 'node:module'
import assert from 'node:assert/strict'

const require = createRequire(import.meta.url)
const rust = await import(new URL('../../js/9router/open-sse/services/kimchiModels.js', import.meta.url).href)
const orig = await import(new URL('../../js/9router/open-sse/services/.kimchiModels.orig.js', import.meta.url).href)

// Real JS strings with lone surrogates — index.cjs's replacer turns them
// into {$utf16:[...]} on the wire automatically.
const U16 = s => s
const enc = v => JSON.parse(JSON.stringify(v))

// Deterministic PRNG.
let seed = 0x9e3779b9
const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff
const pick = a => a[Math.floor(rnd() * a.length)]

const idPool = [
  'gpt-5', 'claude-sonnet-4', 'kimi-k2', '  spaced  ', '', 'x',
  U16('lone\uD800sur'), U16('tab\there'), 'model.with.dots',
]
const namePool = [
  undefined, null, '', 'Display', 42, true, ['a', 'b'], { toString: undefined },
  U16('n\uDFFF'), '  padded  ', 0, 'x'.repeat(50),
]
const provPool = [undefined, 'anthropic', 'openai', '', 7, U16('prov\uD800'), true]
const limPool = [
  undefined, null, {}, { context_window: 100 }, { context_window: '128000', max_output_tokens: '4096' },
  { context_window: 'abc' }, { context_window: 0 }, { context_window: -5 },
  { context_window: '0x10' }, { max_output_tokens: 8192 }, { context_window: '1e3' },
  { context_window: true }, { context_window: [100] }, { context_window: { valueOf: undefined } },
  [], 'str', 5,
]
const modPool = [
  undefined, null, [], ['text'], ['image'], ['text', 'image', 'audio'], ['TEXT'],
  ['image', 'image'], [1, 'text', null, 'image'], 'notarray', { 0: 'text' },
  [U16('text')], [U16('im\uD800age')],
]
const extraPool = [
  undefined, null, 0, 'x', true, [], {}, { nested: { a: 1 } }, U16('k\uD800ey'),
]

function randItem() {
  const r = rnd()
  if (r < 0.08) return pick([null, undefined, 0, 'str', 5, true, [], U16('juststring')])
  const item = {}
  const keys = ['slug', 'id', 'model', 'name', 'display_name', 'displayName',
    'provider', 'reasoning', 'input_modalities', 'limits', 'contextLength',
    'context_length', 'maxOutputTokens', 'max_output_tokens', 'custom_field']
  for (const k of keys) {
    if (rnd() < 0.45) continue
    switch (k) {
      case 'slug': case 'id': case 'model': case 'name': item[k] = pick(idPool); break
      case 'display_name': case 'displayName': item[k] = pick(namePool); break
      case 'provider': item[k] = pick(provPool); break
      case 'reasoning': item[k] = pick([true, false, 1, 'yes', null, undefined]); break
      case 'input_modalities': item[k] = pick(modPool); break
      case 'limits': item[k] = pick(limPool); break
      case 'contextLength': case 'context_length': case 'maxOutputTokens': case 'max_output_tokens':
        item[k] = pick([undefined, null, 0, '128000', '4096', 8192, 'abc', true, -1, '0x10', Infinity, -0]); break
      default: item[k] = pick(extraPool); break
    }
  }
  return item
}

const endpoints = [
  undefined, null, '', '   ', 'https://x.com', 'https://x.com/', 'https://x.com///',
  '  https://padded.io/  ', 'http://a.b/c?d=e', 42, true, [], {}, U16('ep\uD800/'),
  'https://trailing///path/', '/', '///',
]

function canon(v) {
  // Canonicalize for comparison: revive markers are already real JS values
  // on both sides; compare via stable stringify with sorted keys? NO — key
  // order matters for parity of {...item} spread; compare JSON.stringify of
  // a deep-equal that respects order. Use assert.deepStrictEqual which
  // ignores key order — but order is part of observable behavior only via
  // Object.keys; do a key-order check separately.
  return v
}
function keyOrder(v, out = []) {
  if (v && typeof v === 'object' && !Array.isArray(v) && !(v instanceof Uint8Array) && !(v instanceof Date)) {
    out.push(Object.keys(v).join(','))
    for (const k of Object.keys(v)) keyOrder(v[k], out)
  } else if (Array.isArray(v)) v.forEach(x => keyOrder(x, out))
  return out
}

let pass = 0, fail = 0
const fails = []
function check(name, args) {
  let a, b, ea, eb
  try { a = orig[name](...args.map(enc)) } catch (e) { ea = e }
  try { b = rust[name](...args.map(enc)) } catch (e) { eb = e }
  if (ea || eb) {
    if (ea && eb) { pass++; return }
    fail++; fails.push([name, args, `throw mismatch: orig=${ea} rust=${eb}`]); return
  }
  try {
    assert.deepStrictEqual(b, a)
    const ka = JSON.stringify(keyOrder(a)), kb = JSON.stringify(keyOrder(b))
    if (ka !== kb) throw new Error(`key order: orig=${ka} rust=${kb}`)
    pass++
  } catch (e) {
    fail++; fails.push([name, args, e.message.slice(0, 300), a, b])
  }
}

for (const ep of endpoints) check('buildKimchiModelsUrl', [ep])
for (let i = 0; i < 3000; i++) {
  check('normalizeKimchiModel', [randItem()])
  if (i % 7 === 0) check('buildKimchiModelsUrl', [pick(endpoints.concat([U16('x\uD800'), 'http://'.repeat(3)]))])
}
// Hand-picked edge cases.
const edges = [
  { slug: '  ', name: 'N' },
  { slug: '\t\n', id: 'real' },
  { slug: 0, id: 'real', name: 'N' },
  { slug: false, model: 'm', displayName: 'D' },
  { slug: 's', provider: 'Anthropic' },
  { slug: 's', provider: 'anthropic', limits: { context_window: '  100  ' } },
  { slug: 's', limits: 'notobject', contextLength: '500' },
  { slug: 's', limits: ['x'], context_window: undefined },
  { slug: 's', name: { toString: () => 'custom' } },
  { slug: 's', name: ['a', 'b'] },
  { slug: 's', name: null, displayName: 0, display_name: 'D' },
  { slug: 's', reasoning: 1 },
  { slug: 's', input_modalities: 'image' },
  { slug: 's', extra: undefined },
  { slug: 's', __proto__: { polluted: 1 }, name: 'N' },
]
for (const it of edges) check('normalizeKimchiModel', [it])

console.log(`pass=${pass} fail=${fail}`)
for (const f of fails.slice(0, 10)) {
  console.log('FAIL', f[0], JSON.stringify(f[1]).slice(0, 200), '::', f[2])
  if (f[3] !== undefined) { console.log('  orig:', JSON.stringify(f[3])?.slice(0, 300)); console.log('  rust:', JSON.stringify(f[4])?.slice(0, 300)) }
}
process.exit(fail ? 1 : 0)
