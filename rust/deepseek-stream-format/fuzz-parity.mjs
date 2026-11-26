// Fuzz parity: random strings/models/searchResults through all 5 exports.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/executors/deepseek-web/.streamFormat.orig.js');
const adapter = await import('../../js/9router/open-sse/executors/deepseek-web/stream-format.js');

let seed = 0x51ab3;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

function outcome(fn, ...args) {
  try { return { ok: true, value: fn(...args) }; }
  catch (e) { return { ok: false, error: (e?.message ?? String(e)).replace(/[\uD800-\uDFFF]/g, '�') }; }
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}

const frags = ['FINISHED', 'finished', 'SEARCH', 'search', 'WEB_SEARCH', 'web_search',
  'SEARCHING', 'searching', 'think', 'r1', 'reason', 'fold', 'citation:', '[citation:',
  ']', ' ', '\t', '\n', 'a', 'x', '1', '0', 'é', 'ſ', 'K', 'none', 'minimal',
  'search-silent', 'SEARCH-SILENT', 'silent', '12', '007', '999999'];
const scalars = [undefined, null, true, false, 0, 1, -1, 1.5, NaN, Infinity,
  '', ' ', 'x', [], {}, [1], { a: 1 }, { length: 0 }, { length: 2 },
  new Uint8Array([1, 2]), Buffer.from([65])];

function randString() {
  const n = ri(10);
  let s = '';
  for (let i = 0; i < n; i++) s += rand() < 0.75 ? pick(frags) : String.fromCharCode(32 + ri(95));
  return s;
}
function randValue(depth) {
  const r = rand();
  if (depth > 2 || r < 0.5) return rand() < 0.7 ? randString() : pick(scalars);
  if (r < 0.8) {
    const o = {};
    const n = ri(4);
    for (let i = 0; i < n; i++) o[pick(['cite_index', 'title', 'url', 'a', 'type'])] = randValue(depth + 1);
    return o;
  }
  return Array.from({ length: ri(5) }, () => randValue(depth + 1));
}

const N = parseInt(process.env.FUZZ_N || '30000', 10);
const fns1 = ['isThinkingModel', 'isSearchModel', 'cleanDeepSeekToken'];
const fns2 = ['formatStreamContent', 'appendSearchCitations'];
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const kind = rand();
  if (kind < 0.4) {
    const a = randValue(0);
    for (const fn of fns1) {
      const g = outcome(adapter[fn], a), w = outcome(orig[fn], a);
      if (eq(g, w)) pass++; else { fail++; if (fails.length < 10) fails.push({ i, fn, arg: JSON.stringify(a)?.slice(0, 150), got: g, want: w }); }
    }
  } else {
    const a = randValue(0), b = randValue(0);
    for (const fn of fns2) {
      const g = outcome(adapter[fn], a, b), w = outcome(orig[fn], a, b);
      if (eq(g, w)) pass++; else { fail++; if (fails.length < 10) fails.push({ i, fn, arg: [JSON.stringify(a)?.slice(0, 80), JSON.stringify(b)?.slice(0, 80)], got: g, want: w }); }
    }
  }
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
