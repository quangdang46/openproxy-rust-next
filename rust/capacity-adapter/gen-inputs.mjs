// Generates inputs.jsonl for rust-anything record — record-codec markers.
// Object keys restricted to well-formed strings; lone-surrogate VALUES via
// $utf16. Shared object identity / prototypes / custom toString can't cross
// the wire (see parity-manual.mjs notes).
import { writeFileSync } from 'node:fs';

const enc = v => {
  if (v === undefined) return { $undefined: true };
  if (typeof v === 'string') {
    if (!v.isWellFormed()) return { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) };
    return v;
  }
  if (typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)))
    return { $num: Object.is(v, -0) ? '-0' : String(v) };
  if (typeof v === 'bigint') return { $bigint: String(v) };
  if (v instanceof Date) return { $date: Number.isNaN(v.getTime()) ? 'Invalid' : v.toISOString() };
  if (v instanceof Uint8Array && !(v instanceof Buffer)) return { $bytes: Array.from(v) };
  if (Buffer.isBuffer(v)) return { $buffer: Array.from(v) };
  if (v instanceof Map) return { $map: [...v].map(([k, x]) => [enc(k), enc(x)]) };
  if (v instanceof Set) return { $set: [...v].map(enc) };
  if (Array.isArray(v)) return v.map(enc);
  if (v && typeof v === 'object') {
    const o = {};
    for (const [k, x] of Object.entries(v)) {
      if (!k.isWellFormed()) continue;
      o[k] = enc(x);
    }
    return o;
  }
  return v;
};

const lines = [];
const push = (fn, args) => lines.push(JSON.stringify({ fn, args: args.map(enc) }));

// ---- settings corpus (shared by config/strategy/active/models) ----
const entries = [
  undefined, null, 0, '', false, true, 5, 'str', [], {},
  [{ model: 'a' }, { model: 'b', enabled: false }, 'plain', null, 7, { model: '' }, { model: 'oc/mimo-v2.5-free' }],
  { enabled: true }, { enabled: false }, { enabled: 0 }, { enabled: 1 }, { enabled: null },
  { enabled: true, models: ['a', 'b'] }, { enabled: true, models: 'notarray' },
  { enabled: true, models: ['oc/mimo-v2.5-free', 'oc/mimo-v2.6-flash-free', '', null, 5, {}, []] },
  { roundRobin: true }, { roundRobin: 1 }, { roundRobin: 'yes' }, { roundRobin: false },
  { enabled: false, models: ['x'], roundRobin: true },
  { models: [1, 'a'] },
  new Date(0), new Map([['a', 1]]), new Set([1]), new Uint8Array([1, 2]),
];
const clone = v => (v === undefined ? v : JSON.parse(JSON.stringify(v, (k, x) => x)));
const settingsList = [
  undefined, null, 0, '', false, 'str', 5, [], {},
  { capacityAdapter: undefined }, { capacityAdapter: null },
  ...entries.map(e => ({ capacityAdapter: { vision: clone(e) } })),
  ...entries.map(e => ({ capacityAdapter: { pdf: clone(e), audioInput: clone(e), videoInput: clone(e) } })),
  ...entries.map(e => ({ capacityAdapter: clone(e) })),
  { capacityAdapter: { '0': { enabled: true, models: ['idx0'] }, vision: { enabled: true, models: ['v'] } } },
];
const protoSettings = {};
Object.defineProperty(protoSettings, 'capacityAdapter', { value: {}, enumerable: true });
Object.defineProperty(protoSettings.capacityAdapter, '__proto__', { value: { enabled: true, models: ['ownproto'] }, enumerable: true });
settingsList.push(protoSettings);
settingsList.push({ capacityAdapter: new Proxy({}, {}) });

const caps = [
  'vision', 'pdf', 'audioInput', 'videoInput', '__proto__', 'constructor',
  'toString', 'hasOwnProperty', 'VISION', ' vision ', '0', '1', '01', '-0',
  '1.5', '4294967295', 5, true, null, '',
];
const rcs = [
  undefined, null, [], ['vision'], ['pdf', 'vision'], 'vision', 'abc', 5, {},
  new Set(['vision']), new Map([['vision', 1]]), new Uint8Array([0]),
  [null, 'vision', 5, 'audioInput'], ['__proto__', 'vision'],
];

for (const s of settingsList) {
  for (const c of caps) {
    push('getCapacityAdapterConfig', [c, s]);
    push('getCapacityAdapterStrategy', [c, s]);
  }
  push('getCapacityAdapterModels', [s]);
  for (const rc of rcs) push('getActiveAdapterStrategy', [rc, s]);
}

// ---- stripHistoryForContext ----
const msg = (role, content) => ({ role, content });
const stripBodies = [
  undefined, null, 0, '', 'str', 5, true, [], {},
  { messages: 'x' }, { messages: null }, { messages: [] }, { messages: [null] },
  { messages: [undefined, 5, 'x', {}, [], true] },
  { messages: [msg('system', 's'), msg('user', 'u')] },
  { messages: [msg('developer', 'd'), msg('system', 's'), msg('user', 'u')] },
  { messages: [msg('SYSTEM', 'caps'), msg('user', 'u')] },
  { messages: [msg('user', 'only')] },
  { messages: [msg('assistant', 'a'), msg('user', 'u')] },
  { messages: [msg('user', 'u1'), msg('assistant', 'a'), msg('user', 'u2')] },
  { messages: [msg('user', 'u1'), msg('assistant', 'a'), msg('model', 'm'), msg('user', 'u2')] },
  { messages: [msg('user', 'u1'), msg('tool', 't'), msg('user', 'u2')] },
  { messages: [msg('system', 's')] },
  { input: [msg('user', 'i1'), msg('assistant', 'a'), msg('user', 'i2')] },
  { contents: [msg('user', 'c1'), msg('assistant', 'a'), msg('user', 'c2')] },
  { messages: 'notarray', input: [msg('user', 'x'), msg('assistant', 'a'), msg('user', 'y')] },
  { messages: [], input: [msg('user', 'x')] },
  { messages: [msg('user', 'm')], input: [msg('user', 'i')] },
  { messages: [msg('system', 's'), ...Array.from({ length: 10 }, (_, i) => msg(i % 2 ? 'assistant' : 'user', 'm' + i)), msg('user', 'tail')] },
  { messages: [msg('system', 'sys'), ...Array.from({ length: 8 }, (_, i) => msg('user', 'x'.repeat(1000))), msg('assistant', 'a'), msg('user', 'tail')] },
  { messages: [msg('system', null), msg('user', undefined), msg('assistant', { parts: [{ text: 'p' }] }), msg('user', 'tail')] },
  { messages: [msg('system', [{ type: 'text', text: 'blk' }, { text: 'notext' }, 'str', 5, null]), msg('user', 'u'), msg('assistant', 'a'), msg('user', 't')] },
  { messages: [msg('system', 's'), null, msg('user', 'u'), msg('assistant', 'a'), msg('user', 't')] },
  { messages: [msg('system', 's'), undefined, msg('user', 'u'), msg('assistant', 'a'), msg('user', 't')] },
  { messages: [msg('system', 's'), 5, msg('user', 'u'), msg('assistant', 'a'), msg('user', 't')] },
  { messages: [msg('system', String.fromCharCode(0xD800) + 's'), msg('user', 'uuu'), msg('assistant', 'a'), msg('user', 't')] },
  { messages: [msg('user', 'u'), msg('assistant', 'a'), msg('user', 't')], model: 'm', stream: true, nested: { a: [1, 2] } },
];
const stripCw = [undefined, null, 0, 1, 100, 200000, -5, 'x', '1000', '', NaN, Infinity, -Infinity, 5n, 0n, {}, [], [100], true, false, String.fromCharCode(0xD800)];
// Full cross is large; sample cw deterministically per body.
stripBodies.forEach((b, i) => {
  for (const cw of [stripCw[i % stripCw.length], stripCw[(i * 7 + 3) % stripCw.length], stripCw[(i * 13 + 11) % stripCw.length]]) {
    push('stripHistoryForContext', [b, cw]);
  }
});

writeFileSync(new URL('./inputs.jsonl', import.meta.url), lines.join('\n') + '\n');
console.log(`${lines.length} cases`);
