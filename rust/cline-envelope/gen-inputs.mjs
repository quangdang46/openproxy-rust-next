// Generates inputs.jsonl for rust-anything record — record-codec markers.
// unwrapClineEnvelope(body, provider): provider is a plain string on the
// wire; body may carry $-markers for non-JSON values.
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
  if (v && typeof v === 'object')
    return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, enc(x)]));
  return v;
};

const OPT_IN = ['cline', 'clinepass'];
const MISS = ['cl', '', 'deepseek', '__proto__', 'constructor', 'cline '];

const inner = { id: 'chatcmpl-x', choices: [{ index: 0 }], usage: { total_tokens: 3 } };
const bodies = [
  // canonical envelope
  { success: true, data: inner },
  { success: true, data: {} },
  { success: true, data: { extra: 1 } },
  // data guards: array / primitives / falsy / missing
  { success: true, data: [] },
  { success: true, data: [1, 2] },
  { success: true, data: 'str' },
  { success: true, data: 5 },
  { success: true, data: true },
  { success: true, data: null },
  { success: true, data: 0 },
  { success: true, data: false },
  { success: true, data: '' },
  { success: true },
  { success: true, data: undefined },
  // marker-typed data: string/number/undefined → return body; object-likes → return data
  { success: true, data: new Uint8Array([1, 2]) },
  { success: true, data: Buffer.from([104, 105]) },
  { success: true, data: new Map([['k', 1]]) },
  { success: true, data: new Set([1, 2]) },
  { success: true, data: new Date('2025-01-02T03:04:05.000Z') },
  { success: true, data: 'lone\uD800surrogate' },
  { success: true, data: NaN },
  { success: true, data: -0 },
  { success: true, data: 1n },
  // success guards
  { success: false, data: inner },
  { success: 'true', data: inner },
  { success: 1, data: inner },
  { success: null, data: inner },
  { success: undefined, data: inner },
  { data: inner },
  {},
  // nested envelope unwraps only the outer layer
  { success: true, data: { success: true, data: { deep: true } } },
  // non-object / falsy bodies
  null,
  undefined,
  0,
  -0,
  '',
  'x',
  5,
  NaN,
  Infinity,
  -Infinity,
  true,
  false,
  [],
  [1, 2],
  'lone\uD800',
  10n,
  new Date('2025-06-01T00:00:00.000Z'),
  new Map([['success', true]]),
];

const out = [];
const push = (body, provider) =>
  out.push(JSON.stringify({ fn: 'unwrapClineEnvelope', args: [enc(body), provider] }));

for (const b of bodies) for (const p of OPT_IN) push(b, p);
// provider-miss coverage on a representative subset
for (const b of [
  { success: true, data: inner },
  {},
  null,
  { success: true, data: [] },
]) for (const p of MISS) push(b, p);

writeFileSync(new URL('./inputs.jsonl', import.meta.url), out.join('\n') + '\n');
console.log(`wrote ${out.length} cases`);
