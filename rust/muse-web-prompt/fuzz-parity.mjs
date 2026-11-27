// Fuzz parity: random values through the ported muse-web/prompt.js exports.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/executors/muse-web/.prompt.orig.js');
const adapter = await import('../../js/9router/open-sse/executors/muse-web/prompt.js');

let seed = 0x9e3779b9;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

function norm(v, seen = new Set()) {
  if (typeof v === 'function') return { $function: v.name || '' };
  if (v === null || typeof v !== 'object') return v;
  if (seen.has(v)) return '[Circular]';
  seen.add(v);
  if (v instanceof Date) return { $date: Number.isNaN(v.getTime()) ? 'Invalid' : v.toISOString() };
  if (Buffer.isBuffer(v)) return { $buffer: Array.from(v) };
  if (v instanceof Uint8Array) return { $bytes: Array.from(v) };
  if (v instanceof Map) return { $map: [...v].map(([k, x]) => [norm(k, seen), norm(x, seen)]) };
  if (v instanceof Set) return { $set: [...v].map((x) => norm(x, seen)) };
  if (Array.isArray(v)) return v.map((x) => norm(x, seen));
  const out = {};
  for (const [k, x] of Object.entries(v)) out[k] = norm(x, seen);
  return out;
}
function outcome(fn, ...args) {
  try { return { ok: true, value: norm(fn(...args)) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}

const ws = [' ', '\t', '\n', ' ', ' ', '　', '﻿', '\u00a0'];
const words = ['user', 'system', 'developer', 'assistant', 'tool', 'text',
  'input_text', 'output_text', 'image_url', 'input_image', 'hi', 'hello',
  'a', 'b', 'x', 'toString', 'constructor', '__proto__', 'hasOwnProperty',
  'valueOf', 'call', 'apply', 'bind', 'isPrototypeOf', 'propertyIsEnumerable',
  '__defineGetter__', '__defineSetter__', '__lookupGetter__', '__lookupSetter__',
  'toLocaleString', 'content', 'role', 'type', 'url', 'image_url', 'text',
  '💥', 'ſ', 'K', 'İ', 'ı', 'ß', '/', 'SYSTEM', 'User', 'ASSISTANT', ''];
const scalars = [undefined, null, true, false, 0, -0, 1, -1, 1.5, 0.125, 2.675,
  1e21, 1e20, NaN, Infinity, -Infinity, '', ' ', 'x', [], {}, [1, 2], [5],
  { a: 1 }, { toString: undefined }, { valueOf: undefined },
  { toString: null }, { toString: 5 }, { toString: 'x' }, { valueOf: 'x' },
  { valueOf: 5 }, { toString: undefined, valueOf: undefined },
  new Date(0), new Date('invalid'), new Date(1700000000000), new Map(),
  new Map([['k', { role: 'user', content: 'mv' }]]), new Set([1]),
  new Set([{ role: 'user', content: 'sv' }]), Buffer.from('abc'),
  Buffer.from([104, 105]), new Uint8Array([65]), new Uint8Array([104, 105]),
  /re/gi, 5n, -5n, 0n];

function randString() {
  if (rand() < 0.55) return pick(words);
  let s = '';
  const n = ri(12);
  for (let i = 0; i < n; i++) s += rand() < 0.25 ? pick(ws) : String.fromCharCode(32 + ri(95));
  if (rand() < 0.05) s += '\uD800';
  return s;
}
function randValue(depth) {
  const r = rand();
  if (depth > 3 || r < 0.5) {
    if (rand() < 0.6) return randString();
    return pick(scalars);
  }
  if (r < 0.78) {
    const o = {};
    const keys = ['role', 'content', 'type', 'text', 'image_url', 'url',
      'toString', 'valueOf', 'a', ''];
    const n = ri(4);
    for (let i = 0; i < n; i++) o[pick(keys)] = randValue(depth + 1);
    return o;
  }
  return Array.from({ length: ri(4) }, () => randValue(depth + 1));
}

// Message-shaped generator — biases toward realistic shapes.
function randMessage() {
  const r = rand();
  if (r < 0.15) return randValue(0);
  const m = {};
  if (rand() < 0.85) m.role = rand() < 0.7 ? pick(words) : randValue(0);
  if (rand() < 0.9) {
    const cr = rand();
    if (cr < 0.45) m.content = randString();
    else if (cr < 0.75) {
      m.content = Array.from({ length: 1 + ri(3) }, () => {
        const p = { type: pick(partTypesSafe) };
        if (rand() < 0.7) p.text = rand() < 0.6 ? randString() : randValue(0);
        if (rand() < 0.4) p.image_url = rand() < 0.5 ? { url: randString() } : randValue(0);
        return p;
      });
    } else m.content = randValue(0);
  }
  return m;
}
const partTypesSafe = ['text', 'input_text', 'output_text', 'image_url',
  'input_image', 'TEXT', 'other', '', 'toString'];

function randMessages() {
  const r = rand();
  if (r < 0.08) return randValue(0);
  if (r < 0.12) return new Set(Array.from({ length: ri(3) }, randMessage));
  if (r < 0.15) return new Map(Array.from({ length: ri(2) }, (_, i) => ['k' + i, randMessage()]));
  return Array.from({ length: ri(4) }, randMessage);
}

const N = parseInt(process.env.FUZZ_N || '60000', 10);
let pass = 0, fail = 0;
const fails = [];
const jstr = (v) => JSON.stringify(v, (k, x) => typeof x === 'bigint' ? x.toString() + 'n' : x);
const t0 = Date.now();
for (let i = 0; i < N; i++) {
  const m = randMessages();
  for (const fn of ['messageTurns', 'flattenMessages']) {
    const got = outcome(adapter[fn], m);
    const want = outcome(orig[fn], m);
    if (eq(got, want)) pass++;
    else {
      fail++;
      if (fails.length < 40) fails.push({ fn, m: jstr(m)?.slice(0, 140), got: jstr(got)?.slice(0, 220), want: jstr(want)?.slice(0, 220) });
    }
  }
  if ((i + 1) % 10000 === 0) console.log(`${i + 1} iters, ${fail} fails, ${((Date.now() - t0) / 1000).toFixed(0)}s`);
}
console.log(`${pass}/${pass + fail} fuzz checks passed in ${((Date.now() - t0) / 1000).toFixed(0)}s`);
for (const f of fails) console.log('FAIL', jstr(f));
process.exit(fail ? 1 : 0);
