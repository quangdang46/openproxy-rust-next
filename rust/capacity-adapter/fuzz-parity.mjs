// Fuzz parity: random bodies/settings through orig vs rust adapter.
// Run from rust/capacity-adapter/: node fuzz-parity.mjs
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const orig = await import('../../js/9router/open-sse/services/.capacityAdapter.orig.js');
const rust = require('./index.cjs');

let seed = 0x9e3779b9;
const rnd = () => (seed = (seed * 1103515245 + 12345) >>> 0) / 0x100000000;
const pick = a => a[Math.floor(rnd() * a.length)];
const rint = n => Math.floor(rnd() * n);

const ROLES = ['system', 'developer', 'user', 'assistant', 'model', 'tool', 'SYSTEM', '', 5, null, undefined];
const CONTENTS = [
  () => 'x'.repeat(rint(50)), () => '', () => null, () => undefined,
  () => rint(3) ? [{ type: 'text', text: 't'.repeat(rint(30)) }, { text: 'no' }, 's', 7, null] : [{ text: 'only' }],
  () => ({ parts: [{ text: 'p'.repeat(rint(40)) }] }), () => 5, () => true,
  () => String.fromCharCode(0xD800) + 'lone', () => ' '.repeat(rint(10)),
];
const MSG_EXTRA = [undefined, null, 5, 'str', {}, []];
function randMsg() {
  const r = rnd();
  if (r < 0.08) return pick(MSG_EXTRA);
  const m = {};
  if (rnd() < 0.9) m.role = pick(ROLES);
  if (rnd() < 0.9) m.content = pick(CONTENTS)();
  if (rnd() < 0.1) m.parts = [{ text: 'fp'.repeat(rint(5)) }];
  if (rnd() < 0.05) m.extra = rint(100);
  return m;
}
function randBody() {
  const key = pick(['messages', 'input', 'contents', 'other']);
  const b = {};
  if (key !== 'other' || rnd() < 0.3) {
    const n = rint(16);
    b[key] = Array.from({ length: n }, randMsg);
    // sometimes non-array
    if (rnd() < 0.1) b[key] = pick([null, 'str', 5, {}]);
  }
  if (rnd() < 0.3) b.model = pick(['m', 'oc/x', 5, null]);
  if (rnd() < 0.1) b[Symbol.for('sym')] = rint(9);
  return b;
}
const CWS = [undefined, null, 0, 1, 2, 7, 100, 64000, 200000, -1, 'x', '', '500', NaN, Infinity, -Infinity, 5n, 0n, {}, [], [50], true, false, String.fromCharCode(0xD800) + 'cw'];

function randEntry(depth) {
  const r = rnd();
  if (depth > 2 || r < 0.3) return pick([undefined, null, 0, '', false, true, 5, 's', [], {}]);
  if (r < 0.55) {
    const n = rint(5);
    return Array.from({ length: n }, () => {
      const e = rnd();
      if (e < 0.5) return { model: pick(['a', 'oc/mimo-v2.5-free', 'oc/mimo-v2.6-flash-free', '', 5, null, {}]) };
      return pick(['plain', 7, null, 'oc/mimo-v2.5-free', { model: '' }]);
    });
  }
  const o = {};
  if (rnd() < 0.8) o.enabled = pick([true, false, 0, 1, null, undefined, 'x']);
  if (rnd() < 0.5) o.roundRobin = pick([true, false, 1, 0, 'y', null]);
  if (rnd() < 0.7) o.models = Array.from({ length: rint(5) }, () => pick(['m1', 'm2', 'oc/mimo-v2.5-free', '', 5, null, {}, [], 'm1']));
  if (rnd() < 0.1) o.other = rint(9);
  return o;
}
function randSettings() {
  const r = rnd();
  if (r < 0.15) return pick([undefined, null, 0, '', 's', 5, [], {}]);
  const s = {};
  if (rnd() < 0.9) {
    const ca = rnd() < 0.7 ? {} : pick([null, 5, 's', [], [{ model: 'a' }]]);
    if (ca && typeof ca === 'object' && !Array.isArray(ca)) {
      for (const cap of pick([['vision'], ['pdf'], ['vision', 'pdf'], ['vision', 'pdf', 'audioInput', 'videoInput'], ['__proto__'], ['0', 'vision'], ['constructor']])) {
        if (cap !== '__proto__' || rnd() < 0.3) ca[cap] = randEntry();
      }
    }
    s.capacityAdapter = ca;
  }
  return s;
}

function outcome(fn, ...args) { try { return { v: fn(...args) }; } catch (e) { return { e }; } }
function show(x) { return x.e ? `THROW:${x.e.constructor.name}:${x.e.message}` : JSON.stringify(x.v); }

let pass = 0, fail = 0;
const fails = [];
const N = 4000;
for (let i = 0; i < N; i++) {
  // config fns
  const cap = pick(['vision', 'pdf', 'audioInput', 'videoInput', '__proto__', 'constructor', 'x', '0', 5, null, '']);
  const s = randSettings();
  for (const [m, args] of [['getCapacityAdapterConfig', [cap, s]], ['getCapacityAdapterStrategy', [cap, s]], ['getCapacityAdapterModels', [s]], ['getActiveAdapterStrategy', [pick([undefined, null, [], ['vision'], 'vision', 5, {}, new Set(['pdf']), [null, 'audioInput'], 'abc']), s]]]) {
    const a = outcome(mod => mod[m](...args), orig);
    const b = outcome(mod => mod[m](...args), rust);
    if (show(a) === show(b)) pass++;
    else { fail++; if (fails.length < 20) fails.push({ i, m, args: JSON.stringify(args)?.slice(0, 200), sa: show(a).slice(0, 200), sb: show(b).slice(0, 200) }); }
  }
  // strip — identity-aware
  const body = randBody();
  const cw = pick(CWS);
  const a = outcome(() => orig.stripHistoryForContext(body, cw));
  const b = outcome(() => rust.stripHistoryForContext(body, cw));
  if (a.e || b.e) {
    const sa = a.e ? `THROW:${a.e.constructor.name}:${a.e.message}` : 'ok';
    const sb = b.e ? `THROW:${b.e.constructor.name}:${b.e.message}` : 'ok';
    if (sa === sb) pass++;
    else { fail++; if (fails.length < 20) fails.push({ i, m: 'strip-throw', sa, sb, body: JSON.stringify(body)?.slice(0, 200), cw: String(cw) }); }
    continue;
  }
  const sameA = a.v === body, sameB = b.v === body;
  let ok = sameA === sameB;
  if (ok && !sameA) {
    const ka = Object.keys(a.v), kb = Object.keys(b.v);
    ok = JSON.stringify(ka) === JSON.stringify(kb);
    if (ok) for (const k of ka) {
      const va = a.v[k], vb = b.v[k];
      if (Array.isArray(va) && Array.isArray(vb)) {
        if (va.length !== vb.length || !va.every((x, j) => x === vb[j])) { ok = false; break; }
      } else if (va !== vb) { ok = false; break; }
    }
  }
  if (ok) pass++;
  else { fail++; if (fails.length < 20) fails.push({ i, m: 'strip', sa: sameA ? 'same' : JSON.stringify(a.v)?.slice(0, 150), sb: sameB ? 'same' : JSON.stringify(b.v)?.slice(0, 150), body: JSON.stringify(body)?.slice(0, 200), cw: String(cw) }); }
}
console.log(`${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
