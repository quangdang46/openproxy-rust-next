// Fuzz parity: random Nous catalogue payloads + scalar args through both impls.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/services/.nous.orig.js');
const adapter = await import('../../js/9router/open-sse/services/nous.js');

let seed = 0x9e3779b9;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

function outcome(fn, arg) {
  try { return { ok: true, value: fn(arg) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}

const scalars = [undefined, null, true, false, 0, -0, 1, -1, 1.5, 3.0, NaN, Infinity,
  -Infinity, '', ' ', 'x', 'text', ' nousresearch/a ', '0', '0x10', '1e3',
  'abc', '  padded  ', '200', '299', '300', '401', '403', [], [5], [null],
  {}, { a: 1 }, 200, 201, 250, 299, 300, 400, 401, 403, 500, 200.5,
  9007199254740993, 1e21, 'héllo', 'lone\uD800s', '\uD800'];

const idPool = ['a', 'b/c', 'nousresearch/x', 'NOUSRESEARCH/y', ' nous ',
  '', '   ', 5, null, {}, [], 'x'.repeat(50), 'é', '\uD800bad'];
const clPool = [undefined, null, 0, -1, 1, 5, 100, 199999, 200000, 200001,
  250000, 300000, 1e6, 1e21, 3.5, '1000', '250000', '0x10', 'abc', ' 5 ',
  true, false, [], [7], {}, NaN, Infinity];
const tpPool = [undefined, null, 'x', 5, {}, { context_length: undefined },
  { context_length: 123456 }, { context_length: '300000' },
  { max_completion_tokens: 800 }, { max_completion_tokens: '1024' },
  { context_length: null, max_completion_tokens: 1 }];
const namePool = [undefined, null, '', 'Name', 0, 1, 42, false, true, {}, [],
  [1, 2], { x: 1 }, ' spaced '];
const descPool = [undefined, null, '', 'd', 0, 1, false, {}, []];
const pricePool = [undefined, null, 0, -0, '0', '0.0', false, '', [], [0],
  1, 'x', ' 0 ', 0.5, NaN];
const omPool = [undefined, null, 'text', [], ['text'], ['image'], [1, 'text'],
  [' text '], ['TEXT'], {}, 5];

function randModel() {
  const m = {};
  if (rand() < 0.9) m.id = pick(idPool);
  if (rand() < 0.5) m.name = pick(namePool);
  if (rand() < 0.15) m.description = pick(descPool);
  if (rand() < 0.6) m.context_length = pick(clPool);
  if (rand() < 0.4) m.top_provider = pick(tpPool);
  if (rand() < 0.4) {
    const p = {};
    if (rand() < 0.8) p.prompt = pick(pricePool);
    if (rand() < 0.8) p.completion = pick(pricePool);
    if (rand() < 0.9) m.pricing = p;
  }
  if (rand() < 0.4) {
    const a = {};
    if (rand() < 0.8) a.output_modalities = pick(omPool);
    m.architecture = a;
  }
  return m;
}

function randPayload() {
  const r = rand();
  if (r < 0.45) {
    const n = ri(6);
    return Array.from({ length: n }, randModel);
  }
  const wrap = pick(['data', 'models', 'results', null]);
  const inner = rand() < 0.7
    ? Array.from({ length: ri(6) }, randModel)
    : pick(scalars);
  const o = {};
  if (wrap) o[wrap] = inner;
  if (rand() < 0.3) o[pick(['data', 'models', 'results', 'extra'])] = pick(scalars);
  return o;
}

const N = 40000;
let pass = 0, fail = 0;
const fails = [];
const t0 = Date.now();

for (let i = 0; i < N; i++) {
  const fn = pick(['normalizeNousModels', 'normalizeNousFreeModels',
    'normalizeNousModels', 'normalizeNousFreeModels',
    'createNousApiKeyProbe', 'isNousApiKeyAccepted',
    'getNousApiKeyValidationError']);
  const arg = fn.startsWith('normalize') ? randPayload() : pick(scalars);
  const got = outcome(adapter[fn], arg);
  const want = outcome(orig[fn], arg);
  if (eq(got, want)) { pass++; continue; }
  fail++;
  if (fails.length < 10) {
    fails.push({ i, fn, arg: JSON.stringify(arg)?.slice(0, 400), got, want });
  }
}

console.log(`fuzz-parity: ${pass}/${N} pass, ${fail} fail (${Date.now() - t0}ms)`);
for (const f of fails) console.log(JSON.stringify(f, null, 1));
process.exit(fail ? 1 : 0);
