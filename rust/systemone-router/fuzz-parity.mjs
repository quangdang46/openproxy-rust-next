// Seeded fuzz parity: original vs rust/systemone-router index.cjs.
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const orig = await import('../../js/9router/open-sse/services/.systemoneRouter.orig.js');
const rust = require('./index.cjs');

let seed = 0xC0FFEE;
const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff;
const pick = a => a[Math.floor(rnd() * a.length)];
const rint = n => Math.floor(rnd() * n);

const strs = ['', ' ', '  x  ', 'user', 'User', 'message', 'text', 'a', 'b', 'c', '1', '01',
  '😀', String.fromCharCode(0xD800), 'role', 'content', 'hello world', '\t tab \n', 'null', 'undefined'];
const nums = [0, 1, -1, 0.5, 0.9, -0, NaN, Infinity, -Infinity, 5, 100, 1e21, 4294967295];
const bools = [true, false];
const nils = [null, undefined];

function rval(depth) {
  const r = rnd();
  if (depth <= 0 || r < 0.45) return pick([...strs, ...nums.map(String), ...bools, ...nils]);
  if (r < 0.6) return pick(nums);
  if (r < 0.65) return pick(bools);
  if (r < 0.7) return pick(nils);
  if (r < 0.8) {
    const n = rint(4);
    return Array.from({ length: n }, () => rval(depth - 1));
  }
  const o = {};
  const keyPool = strs.filter(x => x.isWellFormed());
  const n = rint(5);
  for (let i = 0; i < n; i++) o[pick(keyPool) || `k${i}`] = rval(depth - 1);
  return o;
}

function rmsg() {
  const o = {};
  if (rnd() < 0.7) o.role = pick(['user', 'assistant', 'User', '', 'system', 5, null]);
  if (rnd() < 0.7) o.type = pick(['message', 'text', '', null]);
  const rc = rnd();
  if (rc < 0.5) o.content = pick(strs);
  else if (rc < 0.75) o.content = Array.from({ length: rint(4) }, () =>
    rnd() < 0.5 ? pick(strs) : { type: pick(['text', 'image', null]), text: pick(strs) });
  else if (rc < 0.85) o.content = rval(1);
  if (rnd() < 0.2) o.text = pick(strs);
  return o;
}

function rbody() {
  const r = rnd();
  if (r < 0.6) {
    const o = {};
    if (rnd() < 0.8) o.messages = Array.from({ length: rint(5) }, () => rmsg());
    if (rnd() < 0.4) o.input = Array.from({ length: rint(4) }, () => rmsg());
    if (rnd() < 0.4) o.prompt = pick(strs);
    if (rnd() < 0.3) o.input = pick(strs);
    return o;
  }
  if (r < 0.75) return rval(2);
  return pick([null, undefined, 5, 'str', [], new Set([1]), new Map([['a', 1]]), new Uint8Array([65, 66])]);
}

function rmax() {
  return pick([undefined, 2000, 0, 1, 5, -3, '4', null, NaN, Infinity, -Infinity, true, 2.7, 'x', {}]);
}

function show(x) {
  return x.e ? `THROW:${x.e.constructor.name}:${x.e.message}` : JSON.stringify(x.v);
}
function outcome(fn, ...args) {
  try { return { v: fn(...args) }; } catch (e) { return { e }; }
}

let pass = 0, fail = 0;
const fails = [];
const N = 6000;
for (let i = 0; i < N; i++) {
  const b = rbody();
  const m = rmax();
  const a = outcome(m2 => m2.extractPromptState(b, m), orig);
  const c = outcome(m2 => m2.extractPromptState(b, m), rust);
  if (show(a) === show(c)) pass++;
  else {
    fail++;
    if (fails.length < 20) fails.push({ i, kind: 'extract', sa: show(a).slice(0, 200), sb: show(c).slice(0, 200) });
  }
}

// buildChoiceCriteria fuzz
for (let i = 0; i < 2000; i++) {
  const l = rnd() < 0.15 ? rval(1) : Array.from({ length: rint(8) }, () => pick([...strs, 5, null, true, {}, []]));
  const a = outcome(m => m.buildChoiceCriteria(l), orig);
  const c = outcome(m => m.buildChoiceCriteria(l), rust);
  if (show(a) === show(c)) pass++;
  else {
    fail++;
    if (fails.length < 20) fails.push({ i, kind: 'criteria', sa: show(a).slice(0, 200), sb: show(c).slice(0, 200) });
  }
}

// parseSystemOneRouteAnswer fuzz
for (let i = 0; i < 3000; i++) {
  const j = rnd() < 0.2 ? rval(2) : {
    answers: { route: {
      choice: pick([...strs, 5, null, {}, []]),
      confidence: pick(nums.concat(['0.5', null, {}, []])),
      probabilities: rnd() < 0.5 ? Object.fromEntries(Array.from({ length: rint(5) }, () => [(pick(strs.filter(x=>x.isWellFormed())) || `k${rint(9)}`), rval(1)])) : pick([null, 5, 'x', [], new Map([['a', 1]]), new Uint8Array([1, 2])]),
    } },
  };
  const a = outcome(m => m.parseSystemOneRouteAnswer(j), orig);
  const c = outcome(m => m.parseSystemOneRouteAnswer(j), rust);
  if (show(a) === show(c)) pass++;
  else {
    fail++;
    if (fails.length < 20) fails.push({ i, kind: 'parse', sa: show(a).slice(0, 200), sb: show(c).slice(0, 200) });
  }
}

// orderModelsByChoice fuzz
for (let i = 0; i < 4000; i++) {
  const models = rnd() < 0.1 ? rval(1) : Array.from({ length: rint(6) }, () => pick([...strs.slice(0, 12), 5, null, NaN]));
  const cr = rnd() < 0.2 ? rval(1) : {
    choice: pick([...strs.slice(0, 12), 5, null, NaN]),
    probabilities: rnd() < 0.6 ? Object.fromEntries(Array.from({ length: rint(5) }, () => [`k${rint(6)}`, pick(nums.concat(['0.5', 'x', null, {}]))])) : pick([null, 5, 'x', [], new Map(), new Date(0)]),
  };
  const a = outcome(m => m.orderModelsByChoice(models, cr), orig);
  const c = outcome(m => m.orderModelsByChoice(models, cr), rust);
  if (show(a) === show(c)) pass++;
  else {
    fail++;
    if (fails.length < 20) fails.push({ i, kind: 'order', sa: show(a).slice(0, 250), sb: show(c).slice(0, 250) });
  }
}

console.log(`pass=${pass} fail=${fail}`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
