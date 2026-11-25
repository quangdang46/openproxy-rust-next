// Manual parity: original open-sse/services/cursorModels.js vs rust/cursor-models.
// Run: node parity-manual.mjs   (from rust/cursor-models)
import { createRequire } from 'node:module'
const require = createRequire(import.meta.url)
const orig = await import('../../js/9router/open-sse/services/cursorModels.js')
const pb = await import('../../js/9router/open-sse/utils/cursorProtobuf.js')
const rust = require('./index.cjs')

const canon = v => JSON.stringify(v, (k, x) => x === undefined ? { $u: 1 } : typeof x === 'number' && !Number.isFinite(x) ? String(x) : x)
const strip = s => s?.replace(/^[A-Za-z]+:/, '').replace(/^TypeError: /, '')

let pass = 0, fail = 0
const fails = []
function check(name, args) {
  let o, r, oErr, rErr
  try { o = orig[name](...args.map(a => structuredClone(a))) } catch (e) { oErr = `${e?.constructor?.name}:${e?.message}` }
  try { r = rust[name](...args.map(a => structuredClone(a))) } catch (e) { rErr = `${e?.constructor?.name}:${e?.message}` }
  const ok = (oErr !== undefined) === (rErr !== undefined) &&
    (oErr !== undefined ? strip(oErr) === strip(rErr) : canon(o) === canon(r))
  if (ok) pass++
  else { fail++; if (fails.length < 30) fails.push({ name, args: JSON.stringify(args, (k,x)=>x instanceof Uint8Array?{u8:[...x].slice(0,40),n:x.length}:x).slice(0, 300), o: String(oErr ?? o).slice(0, 250), r: String(rErr ?? r).slice(0, 250) }) }
}

// ---- payload builders (using the reference encoder) ----
const enc = pb.encodeField
const WT = { VARINT: 0, FIXED64: 1, LEN: 2, FIXED32: 5 }
const concat = (...arrs) => {
  const out = new Uint8Array(arrs.reduce((s, a) => s + a.length, 0))
  let o = 0
  for (const a of arrs) { out.set(a, o); o += a.length }
  return out
}
const details = (fields) => concat(...fields.map(([f, w, v]) => enc(f, w, v)))
const usableEntry = ({ id, mid, name, short, extra = [] }) =>
  details([[1, WT.LEN, id ?? ''], [3, WT.LEN, mid ?? ''], [4, WT.LEN, name ?? ''], [5, WT.LEN, short ?? ''], ...extra])
const usablePayload = (entries) => concat(...entries.map(e => enc(1, WT.LEN, e)))
const availEntry = ({ name, def, chat, agent, hidden, extra = [] }) =>
  details([[1, WT.LEN, name ?? ''], [2, WT.VARINT, def ? 1 : 0], [4, WT.VARINT, chat ? 1 : 0], [5, WT.VARINT, agent ? 1 : 0], [35, WT.VARINT, hidden ? 1 : 0], ...extra])
const availPayload = (entries) => concat(...entries.map(e => enc(2, WT.LEN, e)))

const usableCases = [
  new Uint8Array(0),
  usablePayload([]),
  usablePayload([usableEntry({ id: 'claude-4', name: 'Claude 4' })]),
  usablePayload([
    usableEntry({ id: 'a', name: 'A Name', short: 'A', mid: 'a-mid' }),
    usableEntry({ id: 'b', name: '', short: '', mid: '', }),  // name falls back to id
    usableEntry({ id: 'a', name: 'DUP' }),                    // dedupe
    usableEntry({ id: '  spaced  ', name: ' X ' }),            // trim
    usableEntry({ id: '', name: 'no-id' }),                    // skip
  ]),
  usablePayload([usableEntry({ id: 'uni-☃', name: 'Snowman ☃' })]),
  usablePayload([usableEntry({ id: 'x', extra: [[9, WT.VARINT, 7], [2, WT.FIXED32, 1]] })]),
  // field-1 entries that are varint (number) → skipped
  concat(enc(1, WT.VARINT, 5), enc(1, WT.LEN, usableEntry({ id: 'ok', name: 'OK' }))),
  // wrong field numbers ignored
  concat(enc(7, WT.LEN, usableEntry({ id: 'no', name: 'NO' }))),
]

const availCases = [
  new Uint8Array(0),
  availPayload([]),
  availPayload([availEntry({ name: 'auto', def: true, agent: true })]),
  availPayload([
    availEntry({ name: 'm1', def: true, chat: false, agent: true, hidden: false }),
    availEntry({ name: 'm1', def: false, agent: true }),       // dedupe
    availEntry({ name: 'm2', chat: true, agent: true }),
    availEntry({ name: 'm3', hidden: true, agent: true }),
    availEntry({ name: 'm4', agent: false }),
    availEntry({ name: '' }),                                   // skip
  ]),
]

for (const p of usableCases) { check('parseCursorUsableModels', [p]); check('parseCursorUsableModels', [Buffer.from(p)]); }
for (const p of availCases) { check('parseCursorAvailableModels', [p]); check('parseCursorAvailableModels', [Buffer.from(p)]); }
// non-bytes payloads
for (const p of [null, undefined, 0, 5, -1, 1.5, NaN, Infinity, 'abc', '☃', [], [1, 2, 300, -5], {}, { length: 3 }, new Map([[1, 2]]), true]) {
  check('parseCursorUsableModels', [p])
  check('parseCursorAvailableModels', [p])
}
// string payloads — JS string indexing semantics
for (const p of ['', 'a', '5', '\x08\x01', '☃abc']) {
  check('parseCursorUsableModels', [p])
  check('parseCursorAvailableModels', [p])
}

// ---- mergeCursorModelFlags ----
const availPayload2 = availPayload([
  availEntry({ name: 'claude-4', def: true, agent: true }),
  availEntry({ name: 'gpt-x', chat: true, agent: true, hidden: true }),
])
const usableList = [
  [{ id: 'claude-4', name: 'Claude' }],
  [{ id: 'claude-4', name: 'Claude', extra: 1 }, { id: 'other', name: 'O' }, { name: 'no-id' }, 5, 'str', null],
  [],
  'notarray',
  null,
  [{ id: 'missing' }],
]
for (const m of usableList) {
  check('mergeCursorModelFlags', [m, availPayload2])
  check('mergeCursorModelFlags', [m, new Uint8Array(0)])
}
for (const p of [null, undefined, 5, 'x', [], [1]]) check('mergeCursorModelFlags', [usableList[0], p])
for (const m of [null, undefined, 5, 's', {}, new Map()]) check('mergeCursorModelFlags', [m, availPayload2])

// ---- resolveAutoModelSelection ----
const selCases = [
  null, undefined, [], 'x', {},
  [{ supportsAgent: true, isChatOnly: false, isHidden: false, defaultOn: true, id: 'auto1' }],
  [
    { supportsAgent: true, id: 'no-default' },
    { supportsAgent: true, defaultOn: true, id: 'the-default' },
    { supportsAgent: true, isChatOnly: true, id: 'chat-only' },
    { supportsAgent: true, isHidden: true, id: 'hidden' },
    { supportsAgent: false, id: 'no-agent' },
    { id: 'plain' },
  ],
  [{ supportsAgent: 1, id: 'truthy-agent' }],
  [{ supportsAgent: 'yes', isChatOnly: 0, isHidden: null, id: 'x' }],
  [null], [undefined], [5], ['s'], [true],
  [{ supportsAgent: true }],  // no id → modelId undefined
  [{ supportsAgent: true, id: null }],
  [{ supportsAgent: true, id: 42 }],
]
for (const m of selCases) check('resolveAutoModelSelection', [m])

console.log(`pass=${pass} fail=${fail}`)
for (const f of fails) console.log(JSON.stringify(f))
process.exit(fail ? 1 : 0)
