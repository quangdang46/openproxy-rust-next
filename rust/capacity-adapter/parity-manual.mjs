// Manual parity harness: original capacityAdapter.js vs rust/capacity-adapter.
// Run from rust/capacity-adapter/: node parity-manual.mjs
// Requires .capacityAdapter.orig.js next to the adapter — regenerate with:
//   git show <rev-before-adapter>:js/9router/open-sse/services/capacityAdapter.js > js/9router/open-sse/services/.capacityAdapter.orig.js
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const orig = await import('../../js/9router/open-sse/services/.capacityAdapter.orig.js');
const rust = require('./index.cjs');

let pass = 0, fail = 0;
const fails = [];
function outcome(fn, ...args) {
  try { return { v: fn(...args) }; } catch (e) { return { e }; }
}
function show(x) {
  return x.e ? `THROW:${x.e.constructor.name}:${x.e.message}` : JSON.stringify(x.v);
}
function check(name, method, args) {
  const a = outcome(m => m[method](...args), orig);
  const b = outcome(m => m[method](...args), rust);
  if (show(a) === show(b)) { pass++; return; }
  fail++;
  if (fails.length < 40) fails.push({ name, sa: show(a).slice(0, 300), sb: show(b).slice(0, 300) });
}

// ---------- getCapacityAdapterConfig / Strategy / Models / Active ----------
const caps = [
  undefined, null, 0, '', 'vision', '__proto__', 'constructor', 'toString',
  'hasOwnProperty', 'VISION', ' vision ', 'pdf', 'audioInput', 'videoInput',
  '0', '1', '01', '-0', '1.5', '4294967295', 5, true, {}, [], [1],
  { toString: () => 'vision' }, // can't cross the wire — skipped below
];
const entries = [
  undefined, null, 0, '', false, true, 5, 'str', [], {},
  [{ model: 'a' }, { model: 'b', enabled: false }, 'plain', null, 7, { model: '' }, { model: 'oc/mimo-v2.5-free' }],
  { enabled: true }, { enabled: false }, { enabled: 0 }, { enabled: 1 }, { enabled: null },
  { enabled: true, models: ['a', 'b'] }, { enabled: true, models: 'notarray' },
  { enabled: true, models: ['oc/mimo-v2.5-free', 'oc/mimo-v2.6-flash-free', '', null, 5, {}, []] },
  { roundRobin: true }, { roundRobin: 1 }, { roundRobin: 'yes' }, { roundRobin: false },
  { enabled: false, models: ['x'], roundRobin: true },
  { models: [1, 'a'] }, // enabled defaults true (enabled !== false)
  new Date(0), new Map([['a', 1]]), new Set([1]), new Uint8Array([1, 2]),
];
const settingsList = [
  undefined, null, 0, '', false, 'str', 5, [], {},
  { capacityAdapter: undefined }, { capacityAdapter: null },
  ...entries.map(e => ({ capacityAdapter: { vision: structuredClone(e) } })),
  // NB: entries are cloned per cap — the JSON wire cannot express shared
  // object identity, and JS Set-dedup is by identity. Real settings come
  // from JSON, so distinct-but-equal objects are the realistic case.
  ...entries.map(e => ({ capacityAdapter: { pdf: structuredClone(e), audioInput: structuredClone(e), videoInput: structuredClone(e) } })),
  ...entries.map(e => ({ capacityAdapter: structuredClone(e) })), // array-index caps / direct entry
  { capacityAdapter: { '0': { enabled: true, models: ['idx0'] }, vision: { enabled: true, models: ['v'] } } },
];
// own-property __proto__ entry (object literal __proto__ sets the prototype)
const protoSettings = {};
Object.defineProperty(protoSettings, 'capacityAdapter', { value: {}, enumerable: true });
Object.defineProperty(protoSettings.capacityAdapter, '__proto__', { value: { enabled: true, models: ['ownproto'] }, enumerable: true });
settingsList.push(protoSettings);
// NB: Object.create(null) capacityAdapter can't cross the wire (serializes
// to {} which DOES have Object.prototype → "__proto__" resolves differently).
// JSON-sourced settings always have a prototype, so this is unreachable.
settingsList.push({ capacityAdapter: new Proxy({}, {}) });

for (const s of settingsList) {
  for (const c of caps.slice(0, -1)) { // drop custom-toString object (can't cross wire)
    check(`config(${JSON.stringify(c)?.slice(0, 40)}, settings#)`, 'getCapacityAdapterConfig', [c, s]);
    check(`strategy(${JSON.stringify(c)?.slice(0, 40)})`, 'getCapacityAdapterStrategy', [c, s]);
  }
  check('models()', 'getCapacityAdapterModels', [s]);
  for (const rc of [undefined, null, [], ['vision'], ['pdf', 'vision'], 'vision', 'abc', 5, {}, new Set(['vision']), new Map([['vision', 1]]), new Uint8Array([0]), [null, 'vision', 5, 'audioInput'], ['__proto__', 'vision']]) {
    check(`active(${JSON.stringify(rc)?.slice(0, 50)})`, 'getActiveAdapterStrategy', [rc, s]);
  }
}

// ---------- stripHistoryForContext ----------
// Identity-aware: run both on the SAME body; outputs must agree on
// ===-identity (same body returned) and share element refs.
function stripCheck(name, body, cw) {
  const a = outcome(() => orig.stripHistoryForContext(body, cw));
  const b = outcome(() => rust.stripHistoryForContext(body, cw));
  if (a.e || b.e) {
    const sa = a.e ? `THROW:${a.e.constructor.name}:${a.e.message}` : 'ok';
    const sb = b.e ? `THROW:${b.e.constructor.name}:${b.e.message}` : 'ok';
    if (sa === sb) { pass++; return; }
    fail++; if (fails.length < 40) fails.push({ name, sa, sb }); return;
  }
  const sameA = a.v === body, sameB = b.v === body;
  if (sameA !== sameB) { fail++; if (fails.length < 40) fails.push({ name, sa: `same=${sameA}`, sb: `same=${sameB}` }); return; }
  if (sameA) { pass++; return; }
  // Both new objects: compare own keys and element identity.
  const ka = Object.keys(a.v), kb = Object.keys(b.v);
  if (JSON.stringify(ka) !== JSON.stringify(kb)) { fail++; if (fails.length < 40) fails.push({ name, sa: `keys ${ka}`, sb: `keys ${kb}` }); return; }
  let ok = true;
  for (const k of ka) {
    const va = a.v[k], vb = b.v[k];
    if (Array.isArray(va) && Array.isArray(vb)) {
      if (va.length !== vb.length) { ok = false; break; }
      for (let i = 0; i < va.length; i++) if (va[i] !== vb[i]) { ok = false; break; }
      if (!ok) break;
    } else if (va !== vb) { ok = false; break; }
  }
  // symbol keys too
  const sa = Object.getOwnPropertySymbols(a.v), sb = Object.getOwnPropertySymbols(b.v);
  if (sa.length !== sb.length || !sa.every((s, i) => s === sb[i] && a.v[s] === b.v[s])) ok = false;
  if (ok) pass++; else { fail++; if (fails.length < 40) fails.push({ name, sa: 'elem-mismatch', sb: 'elem-mismatch' }); }
}

const msg = (role, content) => ({ role, content });
const stripBodies = [
  undefined, null, 0, '', 'str', 5, true, [], {},
  { messages: 'x' }, { messages: null }, { messages: [] }, { messages: [null] },
  { messages: [undefined, 5, 'x', {}, [], true] },
  { messages: [msg('system', 's'), msg('user', 'u')] },
  { messages: [msg('developer', 'd'), msg('system', 's'), msg('user', 'u')] },
  { messages: [msg('SYSTEM', 'caps'), msg('user', 'u')] }, // case-sensitive
  { messages: [msg('user', 'only')] },
  { messages: [msg('assistant', 'a'), msg('user', 'u')] }, // assistant first → older empty? older=[assistant]
  { messages: [msg('user', 'u1'), msg('assistant', 'a'), msg('user', 'u2')] },
  { messages: [msg('user', 'u1'), msg('assistant', 'a'), msg('model', 'm'), msg('user', 'u2')] }, // 'model' role counts as assistant
  { messages: [msg('user', 'u1'), msg('tool', 't'), msg('user', 'u2')] }, // no assistant → unchanged
  { messages: [msg('system', 's')] }, // all system → rest empty → unchanged
  { input: [msg('user', 'i1'), msg('assistant', 'a'), msg('user', 'i2')] },
  { contents: [msg('user', 'c1'), msg('assistant', 'a'), msg('user', 'c2')] },
  { messages: 'notarray', input: [msg('user', 'x'), msg('assistant', 'a'), msg('user', 'y')] }, // input wins? messages not array → input
  { messages: [], input: [msg('user', 'x')] }, // messages IS array (empty) → key=messages → unchanged
  { messages: [msg('user', 'm')], input: [msg('user', 'i')] }, // messages wins
  // >6 older messages forces head cap
  { messages: [msg('system', 's'), ...Array.from({length: 10}, (_, i) => msg(i % 2 ? 'assistant' : 'user', 'm' + i)), msg('user', 'tail')] },
  // long content triggers budget drops
  { messages: [msg('system', 'sys'), ...Array.from({ length: 8 }, (_, i) => msg('user', 'x'.repeat(1000))), msg('assistant', 'a'), msg('user', 'tail')] },
  // content variants
  { messages: [msg('system', null), msg('user', undefined), msg('assistant', { parts: [{ text: 'p' }] }), msg('user', 'tail')] },
  { messages: [msg('system', [{ type: 'text', text: 'blk' }, { text: 'notext' }, 'str', 5, null]), msg('user', 'u'), msg('assistant', 'a'), msg('user', 't')] },
  { messages: [msg('system', 's'), null, msg('user', 'u'), msg('assistant', 'a'), msg('user', 't')] }, // null msg → contentOf throws?
  { messages: [msg('system', 's'), undefined, msg('user', 'u'), msg('assistant', 'a'), msg('user', 't')] },
  { messages: [msg('system', 's'), 5, msg('user', 'u'), msg('assistant', 'a'), msg('user', 't')] },
  // lone-surrogate strings in content/role
  { messages: [msg('system', String.fromCharCode(0xD800) + 's'), msg('user', 'u'.repeat(3)), msg('assistant', 'a'), msg('user', 't')] },
  // extra body props preserved
  { messages: [msg('user', 'u'), msg('assistant', 'a'), msg('user', 't')], model: 'm', stream: true, nested: { a: [1, 2] } },
  // symbol-keyed prop
  (() => { const b = { messages: [msg('user', 'u'), msg('assistant', 'a'), msg('user', 't')] }; b[Symbol.for('k')] = 42; return b; })(),
];
const stripCw = [undefined, null, 0, 1, 100, 200000, -5, 'x', '1000', '', NaN, Infinity, -Infinity, 5n, 0n, {}, [], [100], true, false, String.fromCharCode(0xD800)];
for (const b of stripBodies) {
  for (const cw of stripCw) stripCheck(`strip(${JSON.stringify(b)?.slice(0, 50)}, cw=${String(cw)})`, b, cw);
}

console.log(`\n${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
