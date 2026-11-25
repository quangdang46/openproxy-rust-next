// Manual parity harness: original qoderModels.js vs rust/qoder-models adapter.
// Run from js/9router so the original's relative imports resolve.
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const orig = await import('../../js/9router/open-sse/services/.qoderModels.orig.js');
const adapter = await import('../../js/9router/open-sse/services/qoderModels.js');
const rust = require('../../rust/qoder-models/index.cjs');

let pass = 0, fail = 0;
const fails = [];
function outcome(fn, arg) {
  try { return { v: fn(arg) }; } catch (e) { return { e }; }
}
function same(a, b) {
  const sa = a.e ? `THROW:${a.e.constructor.name}:${a.e.message}` : JSON.stringify(a.v);
  const sb = b.e ? `THROW:${b.e.constructor.name}:${b.e.message}` : JSON.stringify(b.v);
  return sa === sb;
}
function check(name, arg, method) {
  const a = outcome(m => m[method](arg), orig);
  const b = outcome(m => m[method](arg), rust);
  if (same(a, b)) { pass++; return; }
  fail++;
  const sa = a.e ? `THROW:${a.e.constructor.name}:${a.e.message}` : JSON.stringify(a.v);
  const sb = b.e ? `THROW:${b.e.constructor.name}:${b.e.message}` : JSON.stringify(b.v);
  if (fails.length < 30) fails.push({ name, sa: sa.slice(0, 300), sb: sb.slice(0, 300) });
}
function checkAdapter(name, arg, method) {
  const a = outcome(m => m[method](arg), orig);
  const b = outcome(() => adapter[method](arg));
  if (same(a, b)) { pass++; return; }
  fail++;
  const sa = a.e ? `THROW:${a.e.constructor.name}:${a.e.message}` : JSON.stringify(a.v);
  const sb = b.e ? `THROW:${b.e.constructor.name}:${b.e.message}` : JSON.stringify(b.v);
  if (fails.length < 30) fails.push({ name, sa: sa.slice(0, 300), sb: sb.slice(0, 300) });
}

const U = s => s; // lone surrogates constructed below
const lone = String.fromCharCode(0xD800);

const catalogs = [
  undefined, null, 0, '', false, NaN, 5, 'x', true, {}, [],
  { models: [] },
  { models: null },
  { models: 0 },
  { models: '' },
  { models: 'ab' },
  { models: lone },
  { models: [null, undefined, 5, 'x', true, {}, [], { id: 'a' }, { id: 'a', name: 'A' }, { id: 5, name: 'N' }, { id: '', name: 'E' }, { id: 0 }, { id: null }, { id: 'smodel' }, { id: 'cmodel' }, { name: 'noname' }] },
  { models: new Set([{ id: 's1' }, { id: 's2', name: 'S2' }]) },
  { models: new Map([['k', { id: 'm1' }]]) },
  { models: new Uint8Array([1, 2, 3]) },
  { models: Buffer.from([9]) },
  { models: {} },
  { models: 5 },
  { models: true },
  { models: new Date(0) },
  { models: [1, 2, 3] },
  { rawConfigs: null },
  { rawConfigs: new Map() },
  { rawConfigs: new Map([['k1', { display_name: 'K1' }], ['k2', {}], ['k3', { display_name: '' }], ['k4', { display_name: 0 }], ['k5', null], ['k6', 'str'], [5, { display_name: 'N5' }], ['', { display_name: 'EMPTY' }], [0, {}], [null, {}], ['smodel', {}], ['cmodel', {}]]) },
  { rawConfigs: [['a', { display_name: 'A' }], ['b'], ['c', null, 'extra'], 'xy', [5], null, [null, {}], [{}, {}]] },
  { rawConfigs: new Set([['s1', { display_name: 'S1' }], 'xy', [5]]) },
  { rawConfigs: 'ab' },
  { rawConfigs: lone },
  { rawConfigs: 5 },
  { rawConfigs: true },
  { rawConfigs: {} },
  { rawConfigs: new Uint8Array([1, 2]) },
  { rawConfigs: new Date(0) },
  { models: [{ id: 'm' }], rawConfigs: new Map([['m', { display_name: 'M' }], ['n', { display_name: 'N' }]]) },
  { models: [{ id: 'smodel', name: 'SM' }], rawConfigs: new Map([['smodel', { display_name: 'RC' }]]) },
  { models: 'str', rawConfigs: 'xy' },
  { models: 5, rawConfigs: {} },
  { models: new Map([[['kk'], { id: 'mi' }]]), rawConfigs: new Map([[['rk'], { display_name: 'RD' }]]) },
];

for (const c of catalogs) {
  const label = `routable(${JSON.stringify(c, (k, v) => v instanceof Map ? [...v] : v instanceof Set ? [...v] : v instanceof Uint8Array ? [...v] : v === undefined ? 'UNDEF' : typeof v === 'bigint' ? String(v)+'n' : typeof v === 'function' ? 'FN' : v)})`;
  check(label, c, 'routableQoderModels');
  checkAdapter(`adapter:${label}`, c, 'routableQoderModels');
}

const tokens = [undefined, null, '', 'pt-', 'pt-x', 'pt-abc-def', 'PT-x', 'xpt-', 5, true, {}, [], ' pt-x', 'pt‑x'];
for (const t of tokens) {
  check(`isQoderPat(${JSON.stringify(t)})`, t, 'isQoderPat');
  checkAdapter(`adapter:isQoderPat(${JSON.stringify(t)})`, t, 'isQoderPat');
}

console.log(`pass=${pass} fail=${fail}`);
for (const f of fails) console.log(JSON.stringify(f, null, 1));
process.exit(fail ? 1 : 0);
