// Fuzz parity: random values through all six pricing.js exports.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/providers/.pricing.orig.js');
const adapter = await import('../../js/9router/open-sse/providers/pricing.js');

let seed = 0x9a11ce55;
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

const ws = [' ', '\t', '\n', ' ', ' ', '　', '﻿'];
const words = ['gpt-5', 'claude-sonnet-4-6', 'deepseek/deepseek-chat',
  'cline-free/deepseek-v4.1-flash', 'cline-free/', 'gh', 'tokenrouter', 'openai',
  'toString', '__proto__', 'constructor', 'hasOwnProperty', 'valueOf',
  'call', 'apply', 'bind', 'prototype', 'length', 'name', 'arguments',
  'caller', 'codex-*', '*-free', 'a*b', 'a.c', 'a+c', 'a?c', 'a^c', 'a$c',
  'a(c)', 'a[c]', 'a{c}', 'a|c', 'a\\c', '**', '*', '', 'gpt-5/x/y', '/',
  'a/', '/a', 'MiniMax-M2.5', 'minimax-m2.5', '💥', 'ſ', 'K', 'İ', 'ı', 'ß',
  'null', 'undefined', 'NaN', 'Infinity', '0x10', '1e3', '-2.5', '0.125',
  '2.675', '1e21', '1e20', '999999999999999900000'];
const scalars = [undefined, null, true, false, 0, -0, 1, -1, 1.5, 0.125, 2.675,
  1e21, 1e20, 999999999999999900000, NaN, Infinity, -Infinity, '', ' ', 'x',
  [], {}, [1, 2], [5], ['a', '/'], { a: 1 }, { toString: undefined },
  { valueOf: undefined }, { toString: null }, { toString: 5 }, { toString: 'x' },
  { valueOf: 'x' }, { valueOf: 5 }, { toString: undefined, valueOf: undefined },
  { prompt_tokens: 100, cached_tokens: 50 }, { input: 3, output: 15 },
  new Date(0), new Date('invalid'), new Date(1700000000000), new Map(),
  new Set([1]), Buffer.from('abc'), Buffer.from([47]), Buffer.from('5'),
  new Uint8Array([53]), new Uint8Array([47]), /re/gi, 5n, -5n, 0n, 123n];

function randString() {
  if (rand() < 0.6) return pick(words);
  let s = '';
  const n = ri(12);
  for (let i = 0; i < n; i++) s += rand() < 0.25 ? pick(ws) : String.fromCharCode(32 + ri(95));
  if (rand() < 0.05) s += '\uD800';
  return s;
}
function randValue(depth) {
  const r = rand();
  if (depth > 2 || r < 0.55) {
    if (rand() < 0.6) return randString();
    return pick(scalars);
  }
  if (r < 0.8) {
    const o = {};
    const keys = ['toString', 'valueOf', 'a', 'prompt_tokens', 'input_tokens',
      'cached_tokens', 'input', 'output', 'cached', 'reasoning',
      'cache_creation', 'completion_tokens', 'output_tokens', 'reasoning_tokens',
      'cache_creation_input_tokens', 'cache_read_input_tokens', ''];
    const n = ri(4);
    for (let i = 0; i < n; i++) o[pick(keys)] = randValue(depth + 1);
    return o;
  }
  return Array.from({ length: ri(4) }, () => randValue(depth + 1));
}

const N = parseInt(process.env.FUZZ_N || '40000', 10);
let pass = 0, fail = 0;
const fails = [];
const t0 = Date.now();
for (let i = 0; i < N; i++) {
  const m = randValue(0);
  const p = randValue(0);
  const checks = [
    ['isFreeModel', [m]],
    ['matchPattern', [p, m]],
    ['getPricingForModel', [p, m]],
    ['formatCost', [m]],
    ['calculateCostFromTokens', [m, p]],
  ];
  for (const [fn, args] of checks) {
    const got = outcome(adapter[fn], ...args);
    const want = outcome(orig[fn], ...args);
    if (eq(got, want)) { pass++; }
    else {
      fail++;
      if (fails.length < 25) fails.push({ fn, args: JSON.stringify(args, (k, v) => typeof v === 'bigint' ? `${v}n` : v === undefined ? '<<undef>>' : typeof v === 'function' ? `fn:${v.name}` : v instanceof Date ? `date:${isNaN(v)?'inv':v.getTime()}` : v instanceof Map ? 'map' : v instanceof Set ? 'set' : Buffer.isBuffer(v) ? 'buf' : v instanceof Uint8Array ? 'u8' : v instanceof RegExp ? String(v) : v)?.slice(0, 220), got: JSON.stringify(got)?.slice(0, 220), want: JSON.stringify(want)?.slice(0, 220) });
    }
  }
  if ((i + 1) % 10000 === 0) console.log(`...${i + 1} iters, ${pass}/${pass + fail}, ${((Date.now() - t0) / 1000).toFixed(0)}s`);
}
console.log(`${pass}/${pass + fail} fuzz checks passed`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
