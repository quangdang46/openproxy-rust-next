// Fuzz parity: random modelId / (controlLabel, reason) values through both
// exports of modeSelection.js.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/executors/gemini-web/.modeSelection.orig.js');
const adapter = await import('../../js/9router/open-sse/executors/gemini-web/modeSelection.js');

let seed = 0x5eed1234;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

function outcome(fn, ...args) {
  try { return { ok: true, value: fn(...args) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}

const ws = [' ', '\t', '\n', ' ', ' ', '　', '﻿'];
const words = ['gemini-3.1-pro', 'gemini-3.7-flash', 'gemini-3.1-flash-lite',
  'unknown_model', 'control_not_found', 'indicator_not_found', 'indicator_mismatch',
  'toString', '__proto__', 'constructor', 'hasOwnProperty', 'valueOf',
  'toLocaleString', 'isPrototypeOf', 'propertyIsEnumerable', '__defineGetter__',
  '__lookupGetter__', '__defineSetter__', '__lookupSetter__', 'null', 'undefined',
  'true', 'false', '0', '1', '1.5', 'NaN', '[object Object]', '[object Map]',
  'flash', 'lite', 'REQUIRED', '', 'x', 'gemini-3.1-pro ', ' gemini-3.7-flash'];
const scalars = [undefined, null, true, false, 0, -0, 1, -1, 1.5, NaN, Infinity,
  -Infinity, '', ' ', 'x', [], {}, [1, 2], { a: 1 }, { toString: undefined },
  { valueOf: undefined }, { toString: null }, { toString: 5 }, { toString: 'x' },
  { valueOf: 'x' }, { toString: undefined, valueOf: undefined },
  new Date(0), new Date('invalid'), new Map(), new Set([1]),
  Buffer.from('abc'), new Uint8Array([1, 2, 300]), 123n];

function randString() {
  if (rand() < 0.65) return pick(words);
  let s = '';
  const n = ri(10);
  for (let i = 0; i < n; i++) s += rand() < 0.3 ? pick(ws) : String.fromCharCode(32 + ri(95));
  return s;
}
function randValue(depth) {
  const r = rand();
  if (depth > 2 || r < 0.5) {
    if (rand() < 0.65) return randString();
    return pick(scalars);
  }
  if (r < 0.8) {
    const o = {};
    const keys = ['toString', 'valueOf', 'a', 'type', 'reason', ''];
    const n = ri(4);
    for (let i = 0; i < n; i++) o[pick(keys)] = randValue(depth + 1);
    return o;
  }
  return Array.from({ length: ri(4) }, () => randValue(depth + 1));
}

const N = parseInt(process.env.FUZZ_N || '40000', 10);
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const id = randValue(0);
  // $date→Date.prototype.toString is tz-bound for valid dates — strip Dates
  // recursively from the label slot (spec documents the approximation).
  const stripDates = v => Array.isArray(v) ? v.map(stripDates)
    : v instanceof Date ? pick(words)
    : v && typeof v === 'object' && !(v instanceof Map) && !(v instanceof Set)
      && !ArrayBuffer.isView(v)
      ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, stripDates(x)]))
      : v;
  const label = stripDates(randValue(0));
  const reason = randValue(0);
  const g1 = outcome(adapter.resolveGeminiModelMode, id);
  const w1 = outcome(orig.resolveGeminiModelMode, id);
  if (eq(g1, w1)) pass++;
  else {
    fail++;
    if (fails.length < 10) fails.push({ i, kind: 'resolve', arg: JSON.stringify(id)?.slice(0, 200), got: g1, want: w1 });
  }
  const g2 = outcome(adapter.describeModeSelectionFailure, label, reason);
  const w2 = outcome(orig.describeModeSelectionFailure, label, reason);
  if (eq(g2, w2)) pass++;
  else {
    fail++;
    if (fails.length < 10) fails.push({ i, kind: 'describe', args: [JSON.stringify(label)?.slice(0, 120), JSON.stringify(reason)?.slice(0, 120)], got: g2, want: w2 });
  }
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
