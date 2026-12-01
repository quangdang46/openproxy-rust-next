// Fuzz parity: random JSON-ish values through index.cjs vs oracle.mjs.
// clampResponsesCallId always gets a pinned entropy.now (adapter contract);
// the sequence counter advances identically on both sides per process run.
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const rust = require('./index.cjs');
const oracle = await import('./oracle.mjs');

let seed = 0x2545F491;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

const SCALARS = [
  undefined, null, true, false, 0, -0, 1, -1, 1.5, -2.75, 1e21, 1e-7, NaN,
  Infinity, -Infinity, '', ' ', 'x', 'call_abc', 'a'.repeat(63), 'a'.repeat(64),
  'a'.repeat(65), 'a'.repeat(200), 'call_', '💩'.repeat(40), '\uD800', '\uD800x',
  'line\nbreak\ttab\r\n', '"quoted"', '{"a":1}', '[1,2]', 'null', '1e999',
  '{bad', '', '   ', '0', '-0', '1e400', '{"k":"v"}', '  {"x":[1,{"y":null}]}  ',
];
function rndValue(depth = 0) {
  if (depth > 3) return pick(SCALARS);
  const r = rand();
  if (r < 0.45) return pick(SCALARS);
  if (r < 0.7) {
    const n = ri(5);
    return Array.from({ length: n }, () => rndValue(depth + 1));
  }
  const n = ri(5);
  const o = {};
  for (let i = 0; i < n; i++) o[pick(['a', 'b', 'type', 'role', 'content', 'text', 'name', 'call_id', 'arguments', 'output', 'image_url', 'file_id', 'detail', 'input', 'instructions', 'items', '0', '1'])] = rndValue(depth + 1);
  return o;
}
function rndBody() {
  const o = {};
  if (rand() < 0.9) o.input = pick([
    rndValue(2),
    Array.from({ length: ri(6) }, () => rndValue(2)),
    'text',
    '',
    '   ',
  ]);
  if (rand() < 0.4) o.instructions = pick(SCALARS);
  if (rand() < 0.3) o.model = 'm';
  if (rand() < 0.2) o.stream = true;
  return o;
}
const ENT = { now: 1700000000999 };

function outcome(mod, fn, args) {
  try { return { ok: true, value: mod[fn](...args) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function norm(v) {
  if (typeof v === 'string' && /[\uD800-\uDFFF]/.test(v)) return { $u16: [...v].length ? Array.from(v).map(c => c.codePointAt(0)) : [] };
  return v;
}
let pass = 0, fail = 0;
function check(fn, args) {
  const a = outcome(rust, fn, args);
  const b = outcome(oracle, fn, args);
  try {
    assert.equal(a.ok, b.ok, `ok mismatch`);
    if (a.ok) assert.deepStrictEqual(a.value, b.value);
    else assert.equal(a.error, b.error);
    pass++;
  } catch (e) {
    fail++;
    if (fail <= 12) console.log('FAIL', fn, JSON.stringify(args).slice(0, 200), '\n got :', JSON.stringify(a).slice(0, 300), '\n want:', JSON.stringify(b).slice(0, 300));
  }
}

const FNS = {
  normalizeResponsesInput: () => [rndValue(1)],
  clampResponsesCallId: () => [rndValue(1), ENT],
  coerceResponsesArguments: () => [rndValue(2)],
  coerceResponsesOutput: () => [rndValue(2)],
  convertResponsesApiFormat: () => [rndBody()],
};
const N = 4000;
for (let i = 0; i < N; i++) {
  const fn = pick(Object.keys(FNS));
  check(fn, FNS[fn]());
}
console.log(`fuzz-parity: ${pass} pass / ${fail} fail`);
process.exit(fail ? 1 : 0);
