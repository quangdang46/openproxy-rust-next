// Generates inputs.jsonl for rust-anything record — record-codec markers.
// normalizeNousModels / normalizeNousFreeModels / createNousApiKeyProbe /
// isNousApiKeyAccepted / getNousApiKeyValidationError are all deterministic.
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

// ---- shared model fragments -------------------------------------------------

const base = { id: 'a/b' };
const tp = (cl, mt) => ({ top_provider: { ...(cl !== undefined ? { context_length: cl } : {}), ...(mt !== undefined ? { max_completion_tokens: mt } : {}) } });

const arch = (om) => ({ architecture: { output_modalities: om } });

// ---- normalizeNousModels ----------------------------------------------------

const modelPool = [
  undefined, null, true, 5, 'x', [], {},
  { id: 'm1' },
  { id: '  padded  ' },
  { id: '   ' },
  { id: '' },
  { id: 5 },
  { id: null },
  { id: {} },
  { id: 'm2', name: 'Pretty Name', description: 'desc' },
  { id: 'm3', name: '' },
  { id: 'm4', name: 0 },
  { id: 'm5', name: false },
  { id: 'm6', name: 42 },
  { id: 'm7', name: { x: 1 } },
  { id: 'm8', name: [1, 2] },
  { id: 'm9', description: '' },
  { id: 'm10', description: 0 },
  { id: 'm11', description: 'd' },
  { id: 'm12', context_length: 1000 },
  { id: 'm13', context_length: '2000' },
  { id: 'm14', context_length: ' 3000 ' },
  { id: 'm15', context_length: 'abc' },
  { id: 'm16', context_length: 0 },
  { id: 'm17', context_length: -5 },
  { id: 'm18', context_length: 3.5 },
  { id: 'm19', context_length: null },
  { id: 'm20', context_length: true },
  { id: 'm21', context_length: [] },
  { id: 'm22', context_length: [5] },
  { id: 'm23', context_length: 1e21 },
  { id: 'm24', context_length: '0x10' },
  { id: 'm25', context_length: 'Infinity' },
  { id: 'm26', context_length: '1e3' },
  { ...base, ...tp(4000, 500) },
  { ...base, ...tp(4000, 500), context_length: null },
  { ...base, ...tp(4000, 500), context_length: 0 },
  { ...base, top_provider: { max_completion_tokens: '800' } },
  { ...base, top_provider: 'x' },
  { ...base, top_provider: null },
  { ...base, top_provider: 5 },
  { ...base, context_length: 9007199254740993 },
  { id: 'nousresearch/foo', context_length: 100 },
  { id: 'other/bar', context_length: 200 },
  { id: 'nousresearch/baz' },
  { id: 'x', architecture: { output_modalities: ['text'] } },
  { id: 'y', architecture: { output_modalities: [] } },
  { id: 'z', architecture: { output_modalities: ['image'] } },
  { id: 'w', architecture: { output_modalities: 'text' } },
  { id: 'v', architecture: null },
  { id: 'u', architecture: 5 },
  { id: 't', architecture: { output_modalities: [1, 'text', null] } },
  { id: 's', architecture: { output_modalities: ['TEXT'] } },
  { id: 'r', architecture: { output_modalities: [' text '] } },
  { id: 'q', name: ' spaced ', context_length: 10, description: 'd', ...arch(['text']) },
];

const payloadPool = [
  undefined, null, true, 5, 'x', [], {},
  [base],
  modelPool,
  { data: modelPool },
  { models: modelPool },
  { results: modelPool },
  { data: null, models: modelPool },
  { data: 0, models: modelPool },
  { data: '', results: modelPool },
  { data: 'x' },
  { data: { models: modelPool } },
  { data: modelPool, models: [] },
  { models: 'nope' },
  { results: 42 },
  { data: [base], extra: 1 },
];

for (const p of payloadPool) push('normalizeNousModels', [p]);
for (const m of modelPool) push('normalizeNousModels', [[m]]);
push('normalizeNousModels', [[undefined, null, base, { id: '  ' }, { id: 'ok', name: 'n' }]]);
push('normalizeNousModels', [[{ id: 'b' }, { id: 'a' }, { id: 'c' }]]);
push('normalizeNousModels', [[{ id: 'z1' }, { id: 'nousresearch/z2' }, { id: 'a1' }, { id: 'nousresearch/a2' }]]);

// ---- normalizeNousFreeModels ------------------------------------------------

const price = (p, c) => ({ pricing: { ...(p !== undefined ? { prompt: p } : {}), ...(c !== undefined ? { completion: c } : {}) } });

const freePool = [
  undefined, null, true, 5, 'x', [], {},
  { id: 'f1', context_length: 300000, ...price(0, 0) },
  { id: 'f2', context_length: 199999, ...price(0, 0) },
  { id: 'f3', context_length: 200000, ...price(0, 0) },
  { id: 'f4', context_length: '250000', ...price(0, 0) },
  { id: 'f5', context_length: 300000, ...price('0', '0.0') },
  { id: 'f6', context_length: 300000, ...price(false, '') },
  { id: 'f7', context_length: 300000, ...price([], [0]) },
  { id: 'f8', context_length: 300000, ...price(null, 0) },
  { id: 'f9', context_length: 300000, ...price(0, null) },
  { id: 'f10', context_length: 300000, ...price(0, 1) },
  { id: 'f11', context_length: 300000, ...price(1, 0) },
  { id: 'f12', context_length: 300000, ...price('x', 0) },
  { id: 'f13', context_length: 300000 },
  { id: 'f14', context_length: 300000, pricing: null },
  { id: 'f15', context_length: 300000, pricing: 'x' },
  { id: 'f16', ...tp(250000), ...price(0, 0) },
  { id: 'f17', ...tp(undefined, 500), ...price(0, 0) },
  { id: 'f18', context_length: 300000, ...price(0, 0), ...arch(['image']) },
  { id: 'f19', context_length: 300000, ...price(0, 0), ...arch(['text']) },
  { id: 'f20', context_length: 300000, ...price(0, 0), architecture: { output_modalities: [] } },
  { id: 'f21', context_length: 100000, ...tp(400000), ...price(0, 0) },
  { id: 'f22', context_length: 500000, ...price(0, 0), name: 'Big' },
  { id: 'nousresearch/f23', context_length: 100000, ...price(0, 0) },
  { id: 'other/f24', context_length: 900000, ...price(0, 0) },
  { id: 'f25', context_length: 300000, ...price(-0, -0) },
  { id: 'f26', context_length: 300000, ...price(' 0 ', '0e0') },
  { id: 'f27', context_length: 300000, ...price(0.0, 0) },
];

for (const m of freePool) push('normalizeNousFreeModels', [[m]]);
push('normalizeNousFreeModels', [freePool.filter(x => x && typeof x === 'object' && x.id)]);
push('normalizeNousFreeModels', [[{ data: freePool }]]);
push('normalizeNousFreeModels', [[{ id: 'a', context_length: 300000, ...price(0,0) }, { id: 'b', context_length: 300000, ...price(0,0) }, { id: 'c', context_length: 500000, ...price(0,0) }]]);
push('normalizeNousFreeModels', [[{ id: 'd', context_length: 400000, ...price(0,0) }, { id: 'e' }, { id: 'f', context_length: 200000, ...price(0,0) }]]);

// ---- createNousApiKeyProbe ---------------------------------------------------

const keyPool = [
  undefined, null, true, false, 0, -0, 5, 1e21, NaN, Infinity, -Infinity, 3.14,
  'x', '', '  key  ', 'héllo', 'line\nbreak',
  [], [1, 2], ['a'], [null], {}, { a: 'b' },
  9007199254740993,
];

// ill-formed strings -> $utf16 markers
keyPool.push('lone\uD800surrogate', '\uD800', 'a\uDC00b');

for (const k of keyPool) push('createNousApiKeyProbe', [k]);

// ---- isNousApiKeyAccepted ----------------------------------------------------

const statusPool = [
  undefined, null, true, false, 0, -0, 1, 199, 200, 201, 204, 250, 299, 300, 301, 399, 400,
  401, 403, 429, 500, 200.5, 199.9, 299.9, NaN, Infinity, -Infinity,
  '200', ' 200 ', '299', '300', 'x', '', '401',
  [], [200], [200, 1], [null], {}, { a: 1 },
  9007199254740993,
];
statusPool.push('2e2', '0x12C'); // 200, 300
for (const s of statusPool) push('isNousApiKeyAccepted', [s]);

// ---- getNousApiKeyValidationError --------------------------------------------

const errPool = [
  undefined, null, true, false, 0, -0, 5, 200, 401, 403, 404, 500, 200.0, 401.5,
  NaN, Infinity,
  '401', '403', 'x', '', '200', ' 401 ',
  [], [401], {}, { a: 'b' },
  9007199254740993, 1e21,
];
errPool.push('lone\uD800err');
for (const s of errPool) push('getNousApiKeyValidationError', [s]);

writeFileSync(new URL('./inputs.jsonl', import.meta.url), lines.join('\n') + '\n');
console.log(`wrote ${lines.length} cases`);
