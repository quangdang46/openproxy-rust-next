// Generates inputs.jsonl for rust-anything record — record-codec markers.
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
    for (const [k, x] of Object.entries(v)) o[k] = enc(x);
    return o;
  }
  return v;
};

const lone = String.fromCharCode(0xD800);
const lines = [];
const push = (fn, args) => lines.push(JSON.stringify({ fn, args: args.map(enc) }));

// isQoderPat
for (const t of [undefined, null, '', 'pt-', 'pt-x', 'pt-abc', 'PT-x', 'xpt-', 5, true, {}, [], ' pt-x', lone, 'pt‑x']) {
  push('isQoderPat', [t]);
}

// routableQoderModels — mirrors parity-manual.mjs coverage
const catalogs = [
  undefined, null, 0, '', false, NaN, 5, 'x', true, {}, [],
  { models: [] }, { models: null }, { models: 0 }, { models: '' }, { models: 'ab' }, { models: lone },
  { models: [null, undefined, 5, 'x', true, {}, [], { id: 'a' }, { id: 'a', name: 'A' }, { id: 5, name: 'N' }, { id: '', name: 'E' }, { id: 0 }, { id: null }, { id: 'smodel' }, { id: 'cmodel' }, { name: 'noname' }] },
  { models: new Set([{ id: 's1' }, { id: 's2', name: 'S2' }]) },
  { models: new Map([['k', { id: 'm1' }]]) },
  { models: new Uint8Array([1, 2, 3]) },
  { models: Buffer.from([9]) },
  { models: {} }, { models: 5 }, { models: true }, { models: new Date(0) }, { models: [1, 2, 3] },
  { rawConfigs: null }, { rawConfigs: new Map() },
  { rawConfigs: new Map([['k1', { display_name: 'K1' }], ['k2', {}], ['k3', { display_name: '' }], ['k4', { display_name: 0 }], ['k5', null], ['k6', 'str'], [5, { display_name: 'N5' }], ['', { display_name: 'EMPTY' }], [0, {}], [null, {}], ['smodel', {}], ['cmodel', {}]]) },
  { rawConfigs: [['a', { display_name: 'A' }], ['b'], ['c', null, 'extra'], 'xy', [5], null, [null, {}], [{}, {}]] },
  { rawConfigs: new Set([['s1', { display_name: 'S1' }], 'xy', [5]]) },
  { rawConfigs: 'ab' }, { rawConfigs: lone }, { rawConfigs: 5 }, { rawConfigs: true }, { rawConfigs: {} },
  { rawConfigs: new Uint8Array([1, 2]) }, { rawConfigs: new Date(0) },
  { models: [{ id: 'm' }], rawConfigs: new Map([['m', { display_name: 'M' }], ['n', { display_name: 'N' }]]) },
  { models: [{ id: 'smodel', name: 'SM' }], rawConfigs: new Map([['smodel', { display_name: 'RC' }]]) },
  { models: 'str', rawConfigs: 'xy' }, { models: 5, rawConfigs: {} },
  { models: new Map([[['kk'], { id: 'mi' }]]), rawConfigs: new Map([[['rk'], { display_name: 'RD' }]]) },
];
for (const c of catalogs) push('routableQoderModels', [c]);

writeFileSync(new URL('./inputs.jsonl', import.meta.url), lines.join('\n') + '\n');
console.log(`${lines.length} cases`);
