// Generates inputs.jsonl for rust-anything record — record-codec markers.
// All three exports are deterministic pure functions.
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

const scalarPool = [
  undefined, null, true, false, 0, 1, -1, 1.5, NaN, Infinity, -Infinity,
  '', ' ', 'a', 'x', 'required', 'REQUIRED', ' Required ', 'any', 'ANY',
  'auto', 'none', 'NONE', ' None ', 'minimal', 'MINIMAL', ' Minimal ',
  'low', 'medium', 'high', 'xhigh', 'max', 'function', 'tool', 'xyz',
  'requiredx', 'none ', ' minimal', '\tnone\n', 'none\u00a0',
  'requ\u0130red', 'ｒｅｑｕｉｒｅｄ', 'x'.repeat(50),
  [], [1, 2], ['required'], {}, { a: 1 }, { type: 'function' },
  { type: 'tool' }, { type: 'any' }, { type: 'auto' }, { type: 'none' },
  { type: 'required' }, { type: '' }, { type: '   ' }, { type: 5 },
  { type: null }, { type: undefined }, { type: {} }, { type: ['function'] },
  { type: ' FUNCTION ' }, { name: 'f' }, { function: {} },
  { type: 'function', name: 'f' }, { TYPE: 'function' },
];

for (const fn of ['isForcingToolChoice', 'requestsThinkingBudget']) {
  for (const a of scalarPool) push(fn, [a]);
}

const bodyPool = [
  undefined, null, true, 5, 'x', [], {},
  { reasoning_effort: 'high' },
  { reasoning_effort: 'none' },
  { reasoning_effort: 'minimal' },
  { reasoning_effort: 'low' },
  { reasoning_effort: ' HIGH ' },
  { reasoning_effort: 'max' },
  { reasoning_effort: 5 },
  { reasoning_effort: null },
  { reasoning_effort: {} },
  { reasoning_effort: ['high'] },
  { tool_choice: 'required' },
  { tool_choice: 'any' },
  { tool_choice: { type: 'function' } },
  { tool_choice: { type: 'tool' } },
  { tool_choice: { type: 'any' } },
  { tool_choice: 'auto' },
  { tool_choice: 'none' },
  { tool_choice: { type: 'auto' } },
  { tool_choice: null },
  { tool_choice: 5 },
  { tool_choice: ['required'] },
  { reasoning_effort: 'high', tool_choice: 'required' },
  { reasoning_effort: 'none', tool_choice: 'auto' },
  { reasoning_effort: 'none', tool_choice: { type: 'function' } },
  { reasoning_effort: 'minimal', tool_choice: 'none' },
  { reasoning_effort: 'medium', tool_choice: { type: 'tool' } },
  { reasoning_effort: 'x', tool_choice: { type: 'any' } },
  { reasoning_effort: 'none', tool_choice: 'none', tools: [1] },
  { other: 1 },
];
for (const b of bodyPool) push('checkGeminiWebUnsupportedControls', [b]);

// Deterministic random bodies
let seed = 777;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const pick = (a) => a[Math.floor(rand() * a.length)];
const words = ['required', 'any', 'auto', 'none', 'minimal', 'function', 'tool',
  'low', 'high', 'medium', 'xhigh', 'max', 'REQUIRED', 'Any', 'NONE', '', ' ', 'x'];
for (let i = 0; i < 300; i++) {
  const kind = rand();
  if (kind < 0.4) {
    push('isForcingToolChoice', [pick(words.concat(scalarPool))]);
  } else if (kind < 0.7) {
    push('requestsThinkingBudget', [pick(words.concat(scalarPool))]);
  } else {
    const body = {};
    if (rand() < 0.8) body.reasoning_effort = rand() < 0.7 ? pick(words) : pick(scalarPool);
    if (rand() < 0.8) body.tool_choice = rand() < 0.6 ? pick(words) : (rand() < 0.5 ? { type: pick(words) } : pick(scalarPool));
    push('checkGeminiWebUnsupportedControls', [body]);
  }
}

writeFileSync(new URL('./inputs.jsonl', import.meta.url), lines.join('\n') + '\n');
console.log(`${lines.length} cases`);
