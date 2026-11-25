// Generates inputs.jsonl for rust-anything record — record-codec markers.
// Object keys are restricted to well-formed strings (serde_json rejects
// lone-surrogate escapes); lone-surrogate VALUES go through $utf16 markers.
// Surrogate-key criteria cases are excluded: the recorder cannot serialize
// lone-surrogate object keys in results — the $utf16obj path is covered by
// parity-manual.mjs instead.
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
      if (!k.isWellFormed()) continue; // codec cannot carry surrogate keys
      o[k] = enc(x);
    }
    return o;
  }
  return v;
};

const lone = String.fromCharCode(0xD800);
const lines = [];
const push = (fn, args) => lines.push(JSON.stringify({ fn, args: args.map(enc) }));

// extractPromptState — mirrors parity-manual coverage
const bodies = [
  undefined, null, 0, '', false, 'str', 5, true, [], {},
  { messages: 'x' }, { messages: null }, { messages: [] }, { messages: [null] },
  { messages: [5, 'x', true, {}, [], [1]] },
  { messages: [{ role: 'user', content: 'hello' }] },
  { messages: [{ role: 'User', content: 'caps' }] },
  { messages: [{ role: 'user', content: '  padded  ' }] },
  { messages: [{ role: 'user', content: '   ' }] },
  { messages: [{ role: 'user', content: '' }] },
  { messages: [{ role: 'user' }] },
  { messages: [{ role: 'user', text: 'textonly' }] },
  { messages: [{ role: 'user', content: null, text: 'viatext' }] },
  { messages: [{ role: 'user', content: 0, text: 'fallback?' }] },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'a' }, { type: 'image' }, 'b', { type: 'text', text: 5 }, { text: 'noType' }, null, 7] }] },
  { messages: [{ role: 'user', content: [{ type: 'text', text: '' }, 'x'] }] },
  { messages: [{ role: 'user', content: 'first' }, { role: 'assistant', content: 'second' }] },
  { messages: [{ role: 'user', content: 'first' }, { content: 'third' }] },
  { messages: [{ type: 'message', content: 'typed' }] },
  { messages: [{ content: 'barecontent' }] },
  { messages: [{ role: '', content: 'emptyrole' }] },
  { messages: [{ role: 0, content: 'numrole' }] },
  { messages: [{ role: 'user', content: lone + 'tail' }] },
  { messages: [{ role: 'user', content: 'lone' + lone }] },
  { messages: 'notarray', input: [{ role: 'user', content: 'viainput' }] },
  { input: [{ type: 'message', role: 'user', content: 'codex' }] },
  { input: 'stringinput', prompt: 'theprompt' },
  { prompt: '  prompttext  ' },
  { input: '  inputtext  ' },
  { prompt: '   ', input: 'realinput' },
  { prompt: 5, input: 'realinput' },
  { messages: [{ role: 'user', content: 'msg' }], prompt: 'prompt' },
  { messages: [{ role: 'user', content: '   ' }], prompt: 'promptfallback' },
  { messages: new Set([{ role: 'user', content: 'setmsg' }]) },
  { messages: new Map([['k', { role: 'user', content: 'mapmsg' }]]) },
  { messages: new Uint8Array([1, 2]) },
  { messages: [{ role: 'user', content: new Date(0) }] },
];
const maxChars = [undefined, 2000, 0, 1, 5, -3, '4', null, NaN, Infinity, -Infinity, 5n, {}, [], true];
for (const b of bodies) {
  push('extractPromptState', [b]);
  push('extractPromptState', [b, 5]);
  push('extractPromptState', [b, -2]);
}
for (const m of maxChars) {
  push('extractPromptState', [{ messages: [{ role: 'user', content: 'hello world' }] }, m]);
  push('extractPromptState', [{ prompt: 'hello world' }, m]);
}

// buildChoiceCriteria
const modelLists = [
  undefined, null, 0, '', 'str', {}, [], [1, 2], [null],
  ['a', 'b', 'a'], [' a ', 'a', '  a  '], ['1', '01', '4294967294', '4294967295', '-0', '1.5', ''],
  ['__proto__', 'x'], ['constructor', 'hasOwnProperty'], ['😀', ' spaced '],
  [5, true, {}, [], null, undefined, 'ok'],
];
for (const l of modelLists) push('buildChoiceCriteria', [l]);

// parseSystemOneRouteAnswer
const jsons = [
  undefined, null, 0, '', 'str', 5, true, [], {},
  { answers: null }, { answers: 5 }, { answers: 'x' }, { answers: {} },
  { answers: { route: null } }, { answers: { route: 5 } }, { answers: { route: 'x' } },
  { answers: { route: [] } }, { answers: { route: {} } },
  { answers: { route: { choice: '' } } },
  { answers: { route: { choice: '  ' } } },
  { answers: { route: { choice: 5 } } },
  { answers: { route: { choice: ' x ' } } },
  { answers: { route: { choice: lone } } },
  { answers: { route: { choice: 'a', confidence: 0.5 } } },
  { answers: { route: { choice: 'a', confidence: NaN } } },
  { answers: { route: { choice: 'a', confidence: Infinity } } },
  { answers: { route: { choice: 'a', confidence: '0.5' } } },
  { answers: { route: { choice: 'a', confidence: null } } },
  { answers: { route: { choice: 'a', probabilities: null } } },
  { answers: { route: { choice: 'a', probabilities: 5 } } },
  { answers: { route: { choice: 'a', probabilities: 'x' } } },
  { answers: { route: { choice: 'a', probabilities: [] } } },
  { answers: { route: { choice: 'a', probabilities: {} } } },
  { answers: { route: { choice: 'a', probabilities: { a: 0.5, b: '0.7', c: 'x', d: null, e: true, f: [3], g: {}, h: undefined } } } },
  { answers: { route: { choice: 'a', probabilities: { '2': 0.2, '10': 0.1, '1': 0.3, 'b': 0.9 } } } },
  { answers: { route: { choice: 'a', probabilities: new Map([['k', 1]]) } } },
  { answers: { route: { choice: 'a', probabilities: new Set([1]) } } },
  { answers: { route: { choice: 'a', probabilities: new Uint8Array([5, 300]) } } },
  { answers: { route: { choice: 'a', probabilities: new Date(0) } } },
  { answers: { route: { choice: 'a', probabilities: { ok: 2 } } } },
];
for (const j of jsons) push('parseSystemOneRouteAnswer', [j]);

// orderModelsByChoice
const orders = [
  [undefined, undefined], [null, null], [0, null], ['', null], ['str', { choice: 'a' }],
  [[], null], [[1], null], [[1, 2], null],
  [['a', 'b'], undefined], [['a', 'b'], null], [['a', 'b'], 5],
  [['a', 'b'], {}], [['a', 'b'], { choice: '' }], [['a', 'b'], { choice: 0 }],
  [['a', 'b'], { choice: 'z' }], [['a', 'b'], { choice: 'a' }],
  [['a', 'b', 'c'], { choice: 'b' }],
  [['a', 'b', 'c'], { choice: 'b', probabilities: null }],
  [['a', 'b', 'c'], { choice: 'b', probabilities: {} }],
  [['a', 'b', 'c'], { choice: 'b', probabilities: { a: 0.9, c: 0.1 } }],
  [['a', 'b', 'c'], { choice: 'b', probabilities: { a: '0.9', c: 'x' } }],
  [['a', 'b', 'c'], { choice: 'b', probabilities: { a: null, c: undefined } }],
  [['a', 'b', 'c'], { choice: 'b', probabilities: [0.1, 0.9, 0.5] }],
  [['0', '1', '2'], { choice: '1', probabilities: [0.1, 0.5, 0.9] }],
  [[1, 2, 3], { choice: 2, probabilities: { '1': 0.9, '3': 0.1 } }],
  [[NaN, 1], { choice: NaN }],
  [[1, NaN], { choice: NaN, probabilities: {} }],
  [['a', 'b'], { choice: 'a', probabilities: { b: null } }],
  [['a', 'b'], { choice: 'a', probabilities: { b: 'x' } }],
  [['a', 'b'], { choice: 'a', probabilities: new Map() }],
  [['a', 'b'], { choice: 'a', probabilities: new Date(0) }],
  [['a', 'a', 'b'], { choice: 'a', probabilities: { b: 1 } }],
  [['x', 'y', 'z', 'w'], { choice: 'y', probabilities: { x: 0.4, z: 0.4, w: 0.2 } }],
  [['m1', 'm2', 'm3', 'm4', 'm5'], { choice: 'm3', probabilities: { m1: 1, m2: 2, m4: 3, m5: 4 } }],
  [[lone, 'a'], { choice: lone, probabilities: {} }],
];
for (const [m, c] of orders) push('orderModelsByChoice', [m, c]);

writeFileSync(new URL('./inputs.jsonl', import.meta.url), lines.join('\n') + '\n');
console.log(`${lines.length} cases`);
