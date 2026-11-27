// Parity: .prompt.orig.js vs prompt.js adapter — curated edge cases.
import assert from 'node:assert/strict'

const orig = await import('../../js/9router/open-sse/executors/muse-web/.prompt.orig.js')
const adapter = await import('../../js/9router/open-sse/executors/muse-web/prompt.js')

let pass = 0, fail = 0
const fails = []
function norm(v) {
  if (typeof v === 'function') return { $function: v.name || '' }
  if (v === undefined) return '<<undef>>'
  if (v instanceof Date) return { $date: Number.isNaN(v.getTime()) ? 'Invalid' : v.toISOString() }
  if (Buffer.isBuffer(v)) return { $buffer: Array.from(v) }
  if (v instanceof Uint8Array) return { $bytes: Array.from(v) }
  if (v instanceof Map) return { $map: [...v].map(([k, x]) => [norm(k), norm(x)]) }
  if (v instanceof Set) return { $set: [...v].map(norm) }
  if (Array.isArray(v)) return v.map(norm)
  if (v !== null && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, norm(x)]))
  return v
}
function outcome(fn, ...args) {
  try { return { ok: true, value: norm(fn(...args)) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function eq(a, b) { try { assert.deepStrictEqual(a, b); return true } catch { return false } }
function check(m) {
  for (const fn of ['messageTurns', 'flattenMessages']) {
    const got = outcome(adapter[fn], m)
    const want = outcome(orig[fn], m)
    if (eq(got, want)) pass++
    else { fail++; if (fails.length < 40) fails.push({ fn, m: JSON.stringify(m)?.slice(0, 120), got: JSON.stringify(got)?.slice(0, 220), want: JSON.stringify(want)?.slice(0, 220) }) }
  }
}

const roles = [undefined, null, '', 'user', 'User', 'USER', 'system', 'developer',
  'assistant', 'tool', 'toString', 'constructor', '__proto__', 'hasOwnProperty',
  'valueOf', 'call', 'apply', 'bind', 'isPrototypeOf', 'propertyIsEnumerable',
  '__defineGetter__', '__lookupSetter__', 'toLocaleString', 0, 1, true, false,
  {}, [], {}, { toString: undefined }, { valueOf: undefined }, { a: 1 }, '💥']
const texts = [undefined, null, '', ' ', '  hi  ', 'a\nb', 0, 1, true, false,
  {}, [], [1, 2], { toString: undefined }, { valueOf: 'x' }, { toString: 'T' },
  { a: 1 }, '💥', new Date(0), /re/g]
const partTypes = [undefined, 'text', 'input_text', 'output_text', 'image_url',
  'input_image', 'TEXT', 'text ', 'other', 0, true, {}, [], null]
const imageUrls = [undefined, null, '', 'http://x', 'https://y/z.png', 0, 5, true,
  {}, { url: 'http://u' }, { url: 5 }, { url: null }, [], 'data:image/png;base64,AA',
  { toString: undefined }]

// messages arg variants
const msgs = [undefined, null, 0, 1, 5, -1, true, false, '', 'ab', 'hello world',
  NaN, Infinity, {}, [], [1, 2], {}, new Map(), new Set(), new Date(0), /re/,
  new Uint8Array([65, 66]), Buffer.from('ab'), 5n, 'x'.repeat(3)]

for (const m of msgs) check(m)

// single-message objects with role/content matrix (sampled)
for (const r of roles) for (const t of texts.slice(0, 12)) {
  check([{ role: r, content: t }])
}
// content part arrays
for (const pt of partTypes) for (const iu of imageUrls.slice(0, 10)) {
  check([{ role: 'user', content: [{ type: pt, text: 'T', image_url: iu }] }])
}
// multi-message sequences
check([{ role: 'user', content: 'only' }])
check([{ role: 'user', content: '  ' }])
check([{ role: 'system', content: 'sys' }])
check([{ role: 'assistant', content: 'a' }, { role: 'user', content: 'u' }])
check([{ content: 'no-role' }])
check([{ role: null, content: 'x' }, { role: 'user', content: 'y' }])
check([{ role: 'user', content: [{ type: 'text', text: 'a' }, { type: 'text', text: 'b' }] }])
check([{ role: 'user', content: 'x' }, null, undefined, 'str', 5, {}, []])
check(new Set([{ role: 'user', content: 'set-item' }, { role: 'assistant', content: 's2' }]))
check([{ role: 'user', content: [{ type: 'image_url', image_url: { url: 'http://a' } }, { type: 'input_image', image_url: 'http://b' }, { type: 'input_image' }] }])
check([{ role: 'user', content: [{ type: 'text', text: '' }, { type: 'text' }] }])
check([{ role: 'toString', content: 'x' }, { role: 'user', content: 'y' }, { role: 'assistant', content: 'z' }])
check([{ role: '__proto__', content: 'x' }, { role: 'user', content: 'y' }])
check([{ role: { toString: undefined }, content: 'x' }, { role: 'user', content: 'y' }])

console.log(`${pass}/${pass + fail} parity checks passed`)
for (const f of fails) console.log('FAIL', JSON.stringify(f))
process.exit(fail ? 1 : 0)
