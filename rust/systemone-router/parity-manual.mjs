// Manual parity harness: original systemoneRouter.js vs rust/systemone-router.
// Run from repo root. The original is preserved as .systemoneRouter.orig.js.
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const orig = await import('../../js/9router/open-sse/services/.systemoneRouter.orig.js');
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

const lone = String.fromCharCode(0xD800);
const U = s => s;

// ---------- extractPromptState ----------
const bodies = [
  undefined, null, 0, '', false, 'str', 5, true, [], {},
  { messages: 'x' }, { messages: null }, { messages: [] }, { messages: [null] },
  { messages: [5, 'x', true, {}, [], [1]] },
  { messages: [{ role: 'user', content: 'hello' }] },
  { messages: [{ role: 'User', content: 'caps' }] },
  { messages: [{ role: 'user', content: '  padded  ' }] },
  { messages: [{ role: 'user', content: '   ' }] },
  { messages: [{ role: 'user', content: '' }] },
  { messages: [{ role: 'user' }] },
  { messages: [{ role: 'user', text: 'textonly' }] },
  { messages: [{ role: 'user', content: null, text: 'viatext' }] },
  { messages: [{ role: 'user', content: 0, text: 'fallback?' }] },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'a' }, { type: 'image' }, 'b', { type: 'text', text: 5 }, { text: 'noType' }, null, 7] }] },
  { messages: [{ role: 'user', content: [{ type: 'text', text: '' }, 'x'] }] },
  { messages: [{ role: 'user', content: 'first' }, { role: 'assistant', content: 'second' }] },
  { messages: [{ role: 'user', content: 'first' }, { content: 'third' }] },
  { messages: [{ type: 'message', content: 'typed' }] },
  { messages: [{ content: 'barecontent' }] },
  { messages: [{ role: '', content: 'emptyrole' }] },
  { messages: [{ role: 0, content: 'numrole' }] },
  { messages: [{ role: 'user', content: lone + 'tail' }] },
  { messages: [{ role: 'user', content: U('lone' + lone) }] },
  { messages: 'notarray', input: [{ role: 'user', content: 'viainput' }] },
  { input: [{ type: 'message', role: 'user', content: 'codex' }] },
  { input: 'stringinput', prompt: 'theprompt' },
  { prompt: '  prompttext  ' },
  { input: '  inputtext  ' },
  { prompt: '   ', input: 'realinput' },
  { prompt: 5, input: 'realinput' },
  { messages: [{ role: 'user', content: 'msg' }], prompt: 'prompt' },
  { messages: [{ role: 'user', content: '   ' }], prompt: 'promptfallback' },
  { messages: new Set([{ role: 'user', content: 'setmsg' }]) },
  { messages: new Map([['k', { role: 'user', content: 'mapmsg' }]]) },
  { messages: new Uint8Array([1, 2]) },
  { messages: [{ role: 'user', content: new Date(0) }] },
];
const maxChars = [undefined, 2000, 0, 1, 5, -3, '4', null, NaN, Infinity, -Infinity, 5n, {}, [], true];
for (const b of bodies) {
  for (const m of [undefined, 5, -2]) {
    check(`extract(${JSON.stringify(b)?.slice(0, 60)},${m})`, 'extractPromptState', m === undefined ? [b] : [b, m]);
  }
}
for (const m of maxChars) {
  check(`extract-max(${String(m)})`, 'extractPromptState', [{ messages: [{ role: 'user', content: 'hello world' }] }, m]);
  check(`extract-max-prompt(${String(m)})`, 'extractPromptState', [{ prompt: 'hello world' }, m]);
}

// ---------- buildChoiceCriteria ----------
const modelLists = [
  undefined, null, 0, '', 'str', {}, [], [1, 2], [null],
  ['a', 'b', 'a'], [' a ', 'a', '  a  '], ['1', '01', '4294967294', '4294967295', '-0', '1.5', ''],
  // NB: lone-surrogate object KEYS degrade to U+FFFD at the serde_json wire
  // boundary (codec limitation shared by all crates) — excluded here.
  ['__proto__', 'x'], ['constructor', 'hasOwnProperty'], ['😀', ' spaced '],
  [5, true, {}, [], null, undefined, 'ok'],
];
for (const l of modelLists) check(`criteria(${JSON.stringify(l)?.slice(0, 60)})`, 'buildChoiceCriteria', [l]);

// ---------- parseSystemOneRouteAnswer ----------
const jsons = [
  undefined, null, 0, '', 'str', 5, true, [], {},
  { answers: null }, { answers: 5 }, { answers: 'x' }, { answers: {} },
  { answers: { route: null } }, { answers: { route: 5 } }, { answers: { route: 'x' } },
  { answers: { route: [] } }, { answers: { route: {} } },
  { answers: { route: { choice: '' } } },
  { answers: { route: { choice: '  ' } } },
  { answers: { route: { choice: 5 } } },
  { answers: { route: { choice: ' x ' } } },
  { answers: { route: { choice: lone } } },
  { answers: { route: { choice: 'a', confidence: 0.5 } } },
  { answers: { route: { choice: 'a', confidence: NaN } } },
  { answers: { route: { choice: 'a', confidence: Infinity } } },
  { answers: { route: { choice: 'a', confidence: '0.5' } } },
  { answers: { route: { choice: 'a', confidence: null } } },
  { answers: { route: { choice: 'a', probabilities: null } } },
  { answers: { route: { choice: 'a', probabilities: 5 } } },
  { answers: { route: { choice: 'a', probabilities: 'x' } } },
  { answers: { route: { choice: 'a', probabilities: [] } } },
  { answers: { route: { choice: 'a', probabilities: {} } } },
  { answers: { route: { choice: 'a', probabilities: { a: 0.5, b: '0.7', c: 'x', d: null, e: true, f: [3], g: {}, h: undefined } } } },
  { answers: { route: { choice: 'a', probabilities: { '2': 0.2, '10': 0.1, '1': 0.3, 'b': 0.9 } } } },
  { answers: { route: { choice: 'a', probabilities: new Map([['k', 1]]) } } },
  { answers: { route: { choice: 'a', probabilities: new Set([1]) } } },
  { answers: { route: { choice: 'a', probabilities: new Uint8Array([5, 300]) } } },
  { answers: { route: { choice: 'a', probabilities: new Date(0) } } },
  { answers: { route: { choice: 'a', probabilities: { __proto__: 1, ok: 2 } } } },
];
for (const j of jsons) check(`parse(${JSON.stringify(j)?.slice(0, 60)})`, 'parseSystemOneRouteAnswer', [j]);

// ---------- orderModelsByChoice ----------
const orders = [
  [undefined, undefined], [null, null], [0, null], ['', null], ['str', { choice: 'a' }],
  [[], null], [[1], null], [[1, 2], null],
  [['a', 'b'], undefined], [['a', 'b'], null], [['a', 'b'], 5],
  [['a', 'b'], {}], [['a', 'b'], { choice: '' }], [['a', 'b'], { choice: 0 }],
  [['a', 'b'], { choice: 'z' }], [['a', 'b'], { choice: 'a' }],
  [['a', 'b', 'c'], { choice: 'b' }],
  [['a', 'b', 'c'], { choice: 'b', probabilities: null }],
  [['a', 'b', 'c'], { choice: 'b', probabilities: {} }],
  [['a', 'b', 'c'], { choice: 'b', probabilities: { a: 0.9, c: 0.1 } }],
  [['a', 'b', 'c'], { choice: 'b', probabilities: { a: '0.9', c: 'x' } }],
  [['a', 'b', 'c'], { choice: 'b', probabilities: { a: null, c: undefined } }],
  [['a', 'b', 'c'], { choice: 'b', probabilities: [0.1, 0.9, 0.5] }],
  [['0', '1', '2'], { choice: '1', probabilities: [0.1, 0.5, 0.9] }],
  [[1, 2, 3], { choice: 2, probabilities: { '1': 0.9, '3': 0.1 } }],
  [[NaN, 1], { choice: NaN }],
  [[1, NaN], { choice: NaN, probabilities: {} }],
  [['a', 'b'], { choice: 'a', probabilities: { b: null } }],
  [['a', 'b'], { choice: 'a', probabilities: { b: 'x' } }],
  [['a', 'b'], { choice: 'a', probabilities: new Map() }],
  [['a', 'b'], { choice: 'a', probabilities: new Date(0) }],
  [['a', 'a', 'b'], { choice: 'a', probabilities: { b: 1 } }],
  [['x', 'y', 'z', 'w'], { choice: 'y', probabilities: { x: 0.4, z: 0.4, w: 0.2 } }],
  [['x', 'y', 'z', 'w'], { choice: 'y', probabilities: { x: 0.4, z: 0.4, w: 0.2, q: 9 } }],
  [['m1', 'm2', 'm3', 'm4', 'm5'], { choice: 'm3', probabilities: { m1: 1, m2: 2, m4: 3, m5: 4 } }],
];
for (const [m, c] of orders) check(`order(${JSON.stringify(m)?.slice(0, 40)},${JSON.stringify(c)?.slice(0, 50)})`, 'orderModelsByChoice', [m, c]);

console.log(`pass=${pass} fail=${fail}`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
