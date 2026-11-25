// Emits inputs.jsonl for `rust-anything record` — same deterministic
// coverage as parity-manual.mjs (lone-surrogate strings stay as plain JS
// strings; the recorder's wire layer carries them as $utf16).
import { writeFileSync } from 'node:fs'

let seed = 0x9e3779b9
const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff
const pick = a => a[Math.floor(rnd() * a.length)]

const idPool = [
  'gpt-5', 'claude-sonnet-4', 'kimi-k2', '  spaced  ', '', 'x',
  'lone\uD800sur', 'tab\there', 'model.with.dots',
]
const namePool = [
  undefined, null, '', 'Display', 42, true, ['a', 'b'],
  'n\uDFFF', '  padded  ', 0, 'x'.repeat(50),
]
const provPool = [undefined, 'anthropic', 'openai', '', 7, 'prov\uD800', true]
const limPool = [
  undefined, null, {}, { context_window: 100 }, { context_window: '128000', max_output_tokens: '4096' },
  { context_window: 'abc' }, { context_window: 0 }, { context_window: -5 },
  { context_window: '0x10' }, { max_output_tokens: 8192 }, { context_window: '1e3' },
  { context_window: true }, { context_window: [100] }, { context_window: {} },
  [], 'str', 5,
]
const modPool = [
  undefined, null, [], ['text'], ['image'], ['text', 'image', 'audio'], ['TEXT'],
  ['image', 'image'], [1, 'text', null, 'image'], 'notarray', { 0: 'text' },
  ['text'], ['im\uD800age'],
]
const extraPool = [undefined, null, 0, 'x', true, [], {}, { nested: { a: 1 } }, 'k\uD800ey']

function randItem() {
  const r = rnd()
  if (r < 0.08) return pick([null, undefined, 0, 'str', 5, true, [], 'juststring'])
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
        item[k] = pick([undefined, null, 0, '128000', '4096', 8192, 'abc', true, -1, '0x10']); break
      default: item[k] = pick(extraPool); break
    }
  }
  return item
}

const endpoints = [
  undefined, null, '', '   ', 'https://x.com', 'https://x.com/', 'https://x.com///',
  '  https://padded.io/  ', 'http://a.b/c?d=e', 42, true, [], {}, 'ep\uD800/',
  'https://trailing///path/', '/', '///',
]

const lines = []
// Record-codec serialization: markers for values plain JSON can't express.
const replacer = function (k, v) {
  const raw = this[k]
  return v === undefined ? { $undefined: true }
    : typeof v === 'string' && !v.isWellFormed() ? { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) }
    : typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? { $num: Object.is(v, -0) ? '-0' : String(v) }
    : v
}
const push = (fn, args) => lines.push(JSON.stringify({ fn, args }, replacer))

for (const ep of endpoints) push('buildKimchiModelsUrl', [ep])
for (let i = 0; i < 1500; i++) {
  push('normalizeKimchiModel', [randItem()])
  if (i % 7 === 0) push('buildKimchiModelsUrl', [pick(endpoints)])
}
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
  { slug: 's', name: 'N', limits: { context_window: [100], max_output_tokens: [5, 6] } },
  { slug: 's', name: 'N', limits: [] },
]
for (const it of edges) push('normalizeKimchiModel', [it])

writeFileSync('inputs.jsonl', lines.join('\n') + '\n')
console.log(`${lines.length} cases`)
