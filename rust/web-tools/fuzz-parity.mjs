// Fuzz parity: random JS values through oracle.mjs and the Rust index.cjs.
// The four entropy-consuming exports get a trailing `{nonce, now}` arg whose
// nonce is resolved via oracle.getToolNonce — the same contract the JS
// adapter uses — so both sides see identical randomness.
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const rust = require('./index.cjs');
const oracle = await import('./oracle.mjs');

let seed = 0x243f6a88;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

function outcome(mod, fn, args) {
  try { return { ok: true, value: mod[fn](...args) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
const norm = (v) => {
  if (v instanceof Date) return { $d: Number.isNaN(v.getTime()) ? 'Invalid' : v.getTime() };
  if (Array.isArray(v)) return v.map(norm);
  if (v instanceof Map) return new Map([...v].map(([k, x]) => [norm(k), norm(x)]));
  if (v instanceof Set) return new Set([...v].map(norm));
  if (v instanceof Uint8Array) return { $u8: Array.from(v) };
  if (Buffer.isBuffer(v)) return { $buf: Array.from(v) };
  if (v && typeof v === 'object' && Object.getPrototypeOf(v) === Object.prototype)
    return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, norm(x)]));
  return v;
};
function eq(a, b) {
  try { assert.deepStrictEqual(norm(a), norm(b)); return true; } catch { return false; }
}
function unrepresentable(v, depth = 0) {
  if (depth > 6) return false;
  if (v === null || v === undefined) return false;
  const t = typeof v;
  if (t === 'function' || t === 'symbol') return true;
  if (t !== 'object') return false;
  if (v instanceof ArrayBuffer || v instanceof DataView || v instanceof RegExp ||
      v instanceof WeakMap || v instanceof WeakSet || v instanceof Promise ||
      v instanceof Error) return true;
  if (Array.isArray(v)) return v.some((x) => unrepresentable(x, depth + 1));
  if (v instanceof Map) return [...v.keys()].concat([...v.values()]).some((x) => unrepresentable(x, depth + 1));
  if (v instanceof Set) return [...v].some((x) => unrepresentable(x, depth + 1));
  if (v instanceof Date || v instanceof Uint8Array || Buffer.isBuffer(v)) return false;
  const proto = Object.getPrototypeOf(v);
  if (proto !== Object.prototype && proto !== null) return true;
  return Object.values(v).some((x) => unrepresentable(x, depth + 1));
}

const NAMES = ['a', 'get_weather', 'search_web', 'x_y', 'MiXeD', 'has space', 'a`b', 'uni☃', ''];
const word = () => pick(['a', 'name', 'arguments', '_nonce', 'tool', 'x', '"', '{', '}', '<', '>']);
function randString() {
  const kind = ri(10);
  if (kind < 3) return pick(NAMES) + (ri(3) ? String(ri(10)) : '');
  if (kind < 5) return '<tool>{"name":"' + pick(NAMES) + '","arguments":' + randJson(0) + '}</tool>';
  if (kind < 6) return '<tool_call name="n">' + randJson(0) + '</tool_call>';
  if (kind < 7) return 'pre ' + '<tool>' + randJson(0) + '</tool>' + ' post ' + '<tool>' + randJson(0) + '</tool>';
  if (kind < 8) return '<｜DSML｜invoke name="' + pick(NAMES) + '">x</｜DSML｜invoke>';
  if (kind < 9) return Array.from({ length: ri(12) }, () => pick(['a', ' ', '\n', '{', '}', '"', '<', 'tool>'])).join('');
  return 'plain ' + ri(100);
}
function randJson(d) {
  if (d > 2) return pick(['1', '"s"', 'null', 'true', '{}']);
  const k = ri(6);
  if (k === 0) return '{"name":"' + pick(NAMES) + '","arguments":' + randJson(d + 1) + '}';
  if (k === 1) return '{"name":"' + pick(NAMES) + '","arguments":{},"_nonce":"' + pick(['n', 'bad', '']) + '"}';
  if (k === 2) return '{"command":"' + pick(NAMES) + '","arguments":' + randJson(d + 1) + '}';
  if (k === 3) return '{bad';
  if (k === 4) return '{"a":' + ri(100) + ',"b":[' + ri(5) + ']}';
  return pick(['{}', '[]', '"x"', '5', 'null', 'True', "{'a':1}"]);
}
function randTool() {
  const k = ri(8);
  if (k === 0) return null;
  if (k === 1) return pick(['x', 5, true]);
  if (k === 2) return {};
  if (k === 3) return { function: null };
  const fn = { name: pick(NAMES) };
  if (ri(2)) fn.description = pick(['d', '', 'has: colon\nand newline', 5, null]);
  if (ri(2)) fn.parameters = ri(2) ? { type: 'object', properties: { a: { type: 'string' } } } : pick([null, 5, 'x', { big: 10n }]);
  return ri(3) === 0 ? fn : { type: 'function', function: fn };
}
function randTools() {
  const n = ri(5);
  return Array.from({ length: n }, randTool);
}
function randRange() {
  const k = ri(8);
  if (k === 0) return { start: ri(20), end: ri(20) };
  if (k === 1) return { start: ri(20) };
  if (k === 2) return {};
  if (k === 3) return { start: pick(['a', '5', null, undefined, -1, 2.7, NaN, Infinity, 10n]), end: pick([0, 5, 'x', undefined, null, 10n]) };
  if (k === 4) return pick([null, undefined, 5, 'x', [1], true]);
  if (k === 5) return { start: ri(100) - 50, end: ri(100) - 50 };
  return { start: 0, end: 0 };
}
function randRanges() {
  const k = ri(10);
  if (k < 7) return Array.from({ length: ri(4) }, randRange);
  if (k === 7) return pick([null, undefined, 5, 'ab', {}, new Set([{ start: 1, end: 2 }]), new Uint8Array([1, 2])]);
  if (k === 8) return 'abc';
  return [];
}
function randMsg() {
  const k = ri(8);
  if (k === 0) return { role: 'user', content: randString() };
  if (k === 1) return { role: 'user', content: [{ type: 'text', text: randString() }] };
  if (k === 2) return { role: pick(['system', 'assistant', 'User', 'tool']), content: randString() };
  if (k === 3) return { role: 'user' };
  if (k === 4) return { role: 'user', content: pick([null, 5, {}, []]) };
  if (k === 5) return pick([null, 'x', 5, {}]);
  return { role: 'user', content: pick(['hi', '', 'multi\nline']) };
}
function randBody() {
  const k = ri(8);
  if (k < 5) return { tools: randTools(), model: 'm' };
  if (k === 5) return {};
  if (k === 6) return { tools: pick([null, 'x', 5, [], {}]) };
  return pick([null, undefined, 'x', 5, [], {}]);
}
const scalars = [undefined, null, 0, -0, NaN, Infinity, -Infinity, '', ' ', 'x', 'ÿ',
  true, false, 5, -7, 1.5, 10n, 0n, -5n, [], [1, 2], [null], {}, { a: 1 },
  'lone\uD800surrogate', '\uD800', 'a\uDFFFb', '☃',
  new Map([['a', 1]]), new Set([1, 2]), new Uint8Array([72, 105]), new Uint8Array(0),
  Buffer.from('hi'), Buffer.alloc(0), Buffer.from([0, 255, 128]),
  new Date('2020-01-02T03:04:05.000Z'), new Date(NaN)];

const ENT_FNS = new Set(['serializeToolsToPrompt', 'parseToolCallsFromText', 'prepareToolMessages', 'buildToolAwareResult']);
const nonceFor = (fn, args) => ({
  nonce: oracle.getToolNonce(
    fn === 'serializeToolsToPrompt' ? args[0]
    : fn === 'prepareToolMessages' ? args[0]?.tools
    : fn === 'parseToolCallsFromText' ? args[2]
    : fn === 'buildToolAwareResult' ? args[1] : null),
  now: pick([0, 1, -1, 1700000000000, 1e15, ri(2 ** 40)]),
});

let pass = 0, fail = 0;
const fails = [];
const N = 20000;
for (let i = 0; i < N; i++) {
  const fn = pick(['getRequestedToolNames', 'resolveRequestedToolName', 'parseLooseJsonObject',
    'stripRanges', 'toArgumentsString', 'serializeToolsToPrompt', 'parseToolCallsFromText',
    'prepareToolMessages', 'buildToolAwareResult']);
  let args;
  switch (fn) {
    case 'getRequestedToolNames': args = [ri(3) ? randTools() : pick(scalars)]; break;
    case 'resolveRequestedToolName':
      args = [ri(2) ? randString() : pick(scalars),
        ri(3) ? randTools() : pick([[], [{ original: 'a', normalized: 'a' }], {}, 'x', null, pick(scalars)])];
      break;
    case 'parseLooseJsonObject': args = [ri(3) ? randJson(0) : randString().slice(0, 60)]; break;
    case 'stripRanges': args = [ri(3) ? randString().slice(0, 80) : pick(scalars), randRanges()]; break;
    case 'toArgumentsString': args = [ri(2) ? randJson(0) : pick(scalars)]; break;
    case 'serializeToolsToPrompt': args = [ri(3) ? randTools() : pick(scalars)]; break;
    case 'parseToolCallsFromText':
      args = [ri(3) ? randString() : pick(scalars), pick(['call', 'x', '', 0, null, undefined, randString().slice(0, 10)]),
        ri(3) ? randTools() : pick([[], randTools(), null, 'x', pick(scalars)])];
      break;
    case 'prepareToolMessages':
      args = [randBody(), ri(3) ? Array.from({ length: ri(4) }, randMsg) : pick(scalars)];
      break;
    case 'buildToolAwareResult':
      args = [ri(3) ? randString() : pick(scalars), ri(3) ? randTools() : pick([[], randTools(), null]),
        pick(['call', 'x', '', 0, null, undefined])];
      break;
  }
  if (args.some(unrepresentable)) continue;
  if (ENT_FNS.has(fn)) args = [...args, nonceFor(fn, args)];
  const got = outcome(rust, fn, args);
  const want = outcome(oracle, fn, args);
  const strip = (o) => (o.ok ? { ok: true, value: o.value } : { ok: false, error: o.error });
  if (eq(strip(got), strip(want))) { pass++; continue; }
  fail++;
  if (fails.length < 30)
    fails.push({ fn, args: JSON.stringify(args, (k, v) => typeof v === 'bigint' ? v + 'n' : v).slice(0, 300), got, want });
}
console.log(`fuzz: ${pass} pass / ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
