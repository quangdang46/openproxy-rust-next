// Fuzz parity: random values through the ported capabilities.js exports plus
// looksLikeVisionModel, with and without a catalog source installed.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/providers/.capabilities.orig.js');
const adapter = await import('../../js/9router/open-sse/providers/capabilities.js');
const vpOrig = await import('../../js/9router/open-sse/providers/.visionPatterns.orig.js');
const vpAdapter = await import('../../js/9router/open-sse/providers/visionPatterns.js');

let seed = 0x51ab3e77;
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

const ws = [' ', '\t', '\n', ' ', ' ', '　', '﻿'];
const words = ['gpt-5', 'claude-opus-4-7', 'claude-sonnet-4-6', 'gemini-4-pro',
  'gemini-3-pro', 'deepseek-v4-pro', 'deepseek/deepseek-v4-pro', 'glm-4.6v',
  'qwen3-vl-plus', 'minimax-m2.5', 'grok-4', 'llama-3.3-70b', 'commandcode',
  'cmc', 'anthropic', 'openai', 'github', 'kiro', 'toString', '__proto__',
  'constructor', 'hasOwnProperty', 'valueOf', 'call', 'apply', 'bind',
  'prototype', 'length', 'name', 'arguments', 'caller', 'vision', 'vl',
  'imageToText', 'image', 'stt', 'tts', 'embedding', 'chat', 'unknown',
  '💥', 'ſ', 'K', 'İ', 'ı', 'ß', '/', 'a/b/c', 'x/', '/y', 'a//b',
  'stable-image', 'flux', 'nanobanana', 'imagine', 't2v', 'i2v', 'dall',
  'sdxl', 'diffusion', 'embed', 'rerank', 'guard', 'moderation', 'tts',
  'stt', 'whisper', 'voice', 'speech', 'audio', 'llava', 'pixtral',
  'internvl', 'cogvlm', 'minicpm-v', 'moondream', 'idefics', 'fuyu',
  'multimodal', 'omni', 'visual', 'glm-4v', 'glm-10v', '4.5v', '9.9v',
  'poolside/laguna-s-2.1-free', 'meituan/longcat-2.0:free',
  'sensenova-6.8-flash-lite', 'claude-fable-5-2', 'claude-haiku-5-5'];
const scalars = [undefined, null, true, false, 0, -0, 1, -1, 1.5, 0.125, 2.675,
  1e21, 1e20, NaN, Infinity, -Infinity, '', ' ', 'x', [], {}, [1, 2], [5],
  ['a', '/'], { a: 1 }, { toString: undefined }, { valueOf: undefined },
  { toString: null }, { toString: 5 }, { toString: 'x' }, { valueOf: 'x' },
  { valueOf: 5 }, { toString: undefined, valueOf: undefined },
  new Date(0), new Date('invalid'), new Date(1700000000000), new Map(),
  new Set([1]), Buffer.from('abc'), Buffer.from([47]), Buffer.from('vision'),
  new Uint8Array([53]), new Uint8Array([47, 118]), /re/gi, 5n, -5n, 0n];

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
    const keys = ['toString', 'valueOf', 'a', 'vision', 'pdf', 'audioInput',
      'videoInput', 'contextWindow', 'maxOutput', 'imageOutput', 'audioOutput',
      'search', 'tools', 'reasoning', 'thinkingFormat', ''];
    const n = ri(4);
    for (let i = 0; i < n; i++) o[pick(keys)] = randValue(depth + 1);
    return o;
  }
  return Array.from({ length: ri(4) }, () => randValue(depth + 1));
}

// Catalog source variants — exercises the lazy refine path with hostile
// return values (functions count calls; both modules see the same source).
const catalogModes = [
  null,
  {
    getModalities: (p, m) => (String(p) === 'p1' ? { vision: true, pdf: m === 'm2' } : null),
    getLimits: (p, m) => (String(m) === 'lim1' ? { contextWindow: 999, maxOutput: 88 } : null),
  },
  {
    getModalities: () => 'weird',
    getLimits: () => ({ contextWindow: 'abc', maxOutput: {} }),
  },
  {
    getModalities: () => { throw new Error('modalities boom') },
    getLimits: () => null,
  },
  {
    getModalities: () => null,
    getLimits: () => { throw new TypeError('limits boom') },
  },
];

const N = parseInt(process.env.FUZZ_N || '40000', 10);
let pass = 0, fail = 0;
const fails = [];
const t0 = Date.now();
for (let i = 0; i < N; i++) {
  const p = randValue(0);
  const m = randValue(0);
  // getCapabilitiesForModel is ~300ms on the JS oracle (226 RegExp compiles
  // per call) — sample it sparsely; the recorded diff covers it densely.
  const checks = [
    ['capabilitiesFromServiceKind', [p]],
    ['isGemini4Model', [m]],
    ['looksLikeVisionModel-direct', [m]],
  ];
  if (i % 10 === 0) checks.push(['getCapabilitiesForModel', [p, m]]);
  const src = pick(catalogModes);
  globalThis.__9rCatalogSource = src;
  for (const [fn, args] of checks) {
    const target = fn === 'looksLikeVisionModel-direct' ? [vpOrig.looksLikeVisionModel, vpAdapter.looksLikeVisionModel] : [orig[fn], adapter[fn]];
    const got = outcome(target[1], ...args);
    const want = outcome(target[0], ...args);
    if (eq(got, want)) { pass++; }
    else {
      fail++;
      if (fails.length < 25) fails.push({ fn, src: src ? 'set' : 'null', args: JSON.stringify(args, (k, v) => typeof v === 'bigint' ? `${v}n` : v === undefined ? '<<undef>>' : typeof v === 'function' ? `fn:${v.name}` : v instanceof Date ? `date:${isNaN(v)?'inv':v.getTime()}` : v instanceof Map ? 'map' : v instanceof Set ? 'set' : Buffer.isBuffer(v) ? 'buf' : v instanceof Uint8Array ? 'u8' : v instanceof RegExp ? String(v) : v)?.slice(0, 220), got: JSON.stringify(got)?.slice(0, 220), want: JSON.stringify(want)?.slice(0, 220) });
    }
  }
  if ((i + 1) % 10000 === 0) console.log(`...${i + 1} iters, ${pass}/${pass + fail}, ${((Date.now() - t0) / 1000).toFixed(0)}s`);
}
globalThis.__9rCatalogSource = null;
console.log(`${pass}/${pass + fail} fuzz checks passed`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
