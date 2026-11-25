// Generates inputs.jsonl for `rust-anything record` — payloads cross as
// plain number arrays (JS decodeMessage treats them identically to
// Uint8Array for these code paths; verified in parity-manual.mjs which
// also exercises real Uint8Array/Buffer).
import { writeFileSync } from 'node:fs'
import { encodeField } from '../../js/9router/open-sse/utils/cursorProtobuf.js'

const lines = []
const emit = (fn, args) => lines.push(JSON.stringify({ fn, args }))
const arr = u8 => Array.from(u8)

const WT = { VARINT: 0, FIXED64: 1, LEN: 2, FIXED32: 5 }
const concat = (...arrs) => {
  const out = new Uint8Array(arrs.reduce((s, a) => s + a.length, 0))
  let o = 0
  for (const a of arrs) { out.set(a, o); o += a.length }
  return out
}
const details = (fields) => concat(...fields.map(([f, w, v]) => encodeField(f, w, v)))
const usableEntry = ({ id = '', mid = '', name = '', short = '', extra = [] }) =>
  details([[1, WT.LEN, id], [3, WT.LEN, mid], [4, WT.LEN, name], [5, WT.LEN, short], ...extra])
const usablePayload = (entries) => concat(...entries.map(e => encodeField(1, WT.LEN, e)))
const availEntry = ({ name = '', def = 0, chat = 0, agent = 0, hidden = 0, extra = [] }) =>
  details([[1, WT.LEN, name], [2, WT.VARINT, def], [4, WT.VARINT, chat], [5, WT.VARINT, agent], [35, WT.VARINT, hidden], ...extra])
const availPayload = (entries) => concat(...entries.map(e => encodeField(2, WT.LEN, e)))

const usablePayloads = [
  new Uint8Array(0),
  usablePayload([]),
  usablePayload([usableEntry({ id: 'claude-4', name: 'Claude 4' })]),
  usablePayload([
    usableEntry({ id: 'a', name: 'A Name', short: 'A', mid: 'a-mid' }),
    usableEntry({ id: 'b' }),
    usableEntry({ id: 'a', name: 'DUP' }),
    usableEntry({ id: '  spaced  ', name: ' X ' }),
    usableEntry({ id: '', name: 'no-id' }),
    usableEntry({ id: 'uni-☃', name: 'Snowman ☃' }),
    usableEntry({ id: 'x', extra: [[9, WT.VARINT, 7], [2, WT.FIXED64, 1.5]] }),
  ]),
  concat(encodeField(1, WT.VARINT, 5), encodeField(1, WT.LEN, usableEntry({ id: 'ok', name: 'OK' }))),
  concat(encodeField(7, WT.LEN, usableEntry({ id: 'no', name: 'NO' }))),
  // truncated / edge byte strings
  Uint8Array.from([0x0a]),
  Uint8Array.from([0x0a, 0x05, 0x0a]),
  Uint8Array.from([0xff, 0xff, 0xff, 0xff, 0x7f]),
  Uint8Array.from([0x0a, 0x02, 0x08, 0x96, 0x01]),
]
for (const p of usablePayloads) {
  emit('parseCursorUsableModels', [arr(p)])
  emit('parseCursorUsableModels', [arr(p).map((b, i) => i % 7 === 0 ? b + 256 : b)]) // >255 elements
}
for (const p of [null, undefined, 0, 5, -1, 1.5, 'abc', '☃', [], [1, 2, 300, -5], {}, { length: 3 }, true, '5']) {
  emit('parseCursorUsableModels', [p])
}

const availPayloads = [
  new Uint8Array(0),
  availPayload([]),
  availPayload([availEntry({ name: 'auto', def: 1, agent: 1 })]),
  availPayload([
    availEntry({ name: 'm1', def: 1, agent: 1 }),
    availEntry({ name: 'm1', agent: 1 }),
    availEntry({ name: 'm2', chat: 1, agent: 1 }),
    availEntry({ name: 'm3', hidden: 1, agent: 1 }),
    availEntry({ name: 'm4' }),
    availEntry({ name: '' }),
  ]),
]
for (const p of availPayloads) emit('parseCursorAvailableModels', [arr(p)])
for (const p of [null, undefined, 5, 'x', [], [1], {}, true]) emit('parseCursorAvailableModels', [p])

// mergeCursorModelFlags
const avail2 = availPayload([
  availEntry({ name: 'claude-4', def: 1, agent: 1 }),
  availEntry({ name: 'gpt-x', chat: 1, agent: 1, hidden: 1 }),
])
const modelLists = [
  [{ id: 'claude-4', name: 'Claude' }],
  [{ id: 'claude-4', name: 'Claude', extra: 1 }, { id: 'other', name: 'O' }, { name: 'no-id' }, 5, 'str', null],
  [], 'notarray', null, [{ id: 'missing' }],
]
for (const m of modelLists) {
  emit('mergeCursorModelFlags', [m, arr(avail2)])
  emit('mergeCursorModelFlags', [m, arr(new Uint8Array(0))])
}
for (const p of [null, undefined, 5, 'x', [], [1]]) emit('mergeCursorModelFlags', [modelLists[0], p])
for (const m of [null, undefined, 5, 's', {}, []]) emit('mergeCursorModelFlags', [m, arr(avail2)])

// resolveAutoModelSelection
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
  [{ supportsAgent: true }], [{ supportsAgent: true, id: null }], [{ supportsAgent: true, id: 42 }],
]
for (const m of selCases) emit('resolveAutoModelSelection', [m])

writeFileSync('inputs.jsonl', lines.join('\n') + '\n')
console.log(`${lines.length} cases`)
