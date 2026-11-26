// Fuzz parity: random tool_choice / reasoning_effort / body values through
// all three exports of capabilities.js.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/executors/gemini-web/.capabilities.orig.js');
const adapter = await import('../../js/9router/open-sse/executors/gemini-web/capabilities.js');

let seed = 0xabcdef01;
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

const ws = [' ', '\t', '\n', '\u00a0', '\u2003', '\u3000', '\ufeff'];
const words = ['required', 'any', 'auto', 'none', 'minimal', 'function', 'tool',
  'low', 'high', 'medium', 'xhigh', 'max', 'REQUIRED', 'Any', 'NONE',
  'required ', ' any', 'none\t', 'minimal\n', 'function ', ' tool',
  'requIred', 'ny', 'ｒｅｑｕｉｒｅｄ', '', ' ', 'x'];
const scalars = [undefined, null, true, false, 0, 1, -1, 1.5, NaN, Infinity,
  '', ' ', 'x', [], {}, [1, 2], { a: 1 }];

function randString() {
  if (rand() < 0.6) return pick(words);
  let s = '';
  const n = ri(12);
  for (let i = 0; i < n; i++) s += rand() < 0.3 ? pick(ws) : String.fromCharCode(32 + ri(95));
  return s;
}
function randValue(depth) {
  const r = rand();
  if (depth > 2 || r < 0.45) {
    if (rand() < 0.7) return randString();
    return pick(scalars);
  }
  if (r < 0.75) {
    const o = {};
    const n = ri(4);
    for (let i = 0; i < n; i++) o[pick(['type', 'name', 'function', 'reasoning_effort', 'tool_choice', 'a', ''])] = randValue(depth + 1);
    return o;
  }
  return Array.from({ length: ri(4) }, () => randValue(depth + 1));
}

const N = parseInt(process.env.FUZZ_N || '30000', 10);
const fns = ['isForcingToolChoice', 'requestsThinkingBudget', 'checkGeminiWebUnsupportedControls'];
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const arg = rand() < 0.5 ? randValue(0)
    : rand() < 0.5 ? { reasoning_effort: randValue(1), tool_choice: randValue(1), extra: randValue(1) }
    : randValue(0);
  for (const fn of fns) {
    const g = outcome(adapter[fn], arg);
    const w = outcome(orig[fn], arg);
    if (eq(g, w)) pass++;
    else {
      fail++;
      if (fails.length < 10) fails.push({ i, fn, arg: JSON.stringify(arg)?.slice(0, 200), got: g, want: w });
    }
  }
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
