// Generates inputs.jsonl for rust-anything record — record-codec markers.
// Deterministic (no clock/env). $date excluded from String()/lookup-key
// positions (tz-bound Date.prototype.toString divergence — see spec).
import { writeFileSync } from 'node:fs';

const enc = v => {
  if (v === undefined) return { $undefined: true };
  if (typeof v === 'string') {
    if (!v.isWellFormed()) return { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) };
    return v;
  }
  if (typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)))
    return { $num: Object.is(v, -0) ? '-0' : String(v) };
  if (typeof v === 'bigint') return { $bigint: String(v) };
  if (v instanceof Date) return { $date: Number.isNaN(v.getTime()) ? 'Invalid' : v.toISOString() };
  if (v instanceof Uint8Array && !(v instanceof Buffer)) return { $bytes: Array.from(v) };
  if (Buffer.isBuffer(v)) return { $buffer: Array.from(v) };
  if (v instanceof Map) return { $map: [...v].map(([k, x]) => [enc(k), enc(x)]) };
  if (v instanceof Set) return { $set: [...v].map(enc) };
  if (Array.isArray(v)) return v.map(enc);
  if (v && typeof v === 'object') {
    const o = {};
    for (const [k, x] of Object.entries(v)) {
      if (!k.isWellFormed()) continue;
      o[k] = enc(x);
    }
    return o;
  }
  return v;
};

const hasDate = (v) => {
  if (v instanceof Date) return true;
  if (Array.isArray(v)) return v.some(hasDate);
  if (v && typeof v === 'object' && !(v instanceof Date) && !(v instanceof Map) && !(v instanceof Set) && !Buffer.isBuffer(v) && !(v instanceof Uint8Array))
    return Object.values(v).some(hasDate);
  return false;
};
const stripDate = (v) => {
  if (v instanceof Date) return undefined;
  if (Array.isArray(v)) return v.map(stripDate);
  if (v && typeof v === 'object' && !Buffer.isBuffer(v) && !(v instanceof Uint8Array) && !(v instanceof Map) && !(v instanceof Set)) {
    const o = {};
    for (const [k, x] of Object.entries(v)) { const y = stripDate(x); if (y !== undefined || x === undefined) o[k] = y === undefined ? { $undefined: true } : y; }
    return o;
  }
  return v;
};

const lines = [];
const push = (fn, args) => lines.push(JSON.stringify({ fn, args: args.map(enc) }));

// ---- pools ----
const protoKeys = ['toString', '__proto__', 'constructor', 'hasOwnProperty',
  'valueOf', 'toLocaleString', 'isPrototypeOf', 'propertyIsEnumerable',
  '__defineGetter__', '__defineSetter__', '__lookupGetter__', '__lookupSetter__'];
const fnKeys = ['call', 'apply', 'bind', 'length', 'name', 'prototype',
  'arguments', 'caller'];
const models = [
  undefined, null, true, false, 0, -0, 1, 1.5, NaN, Infinity, -Infinity,
  '', ' ', 'gpt-5', 'GPT-5', 'claude-sonnet-4-6', 'claude-opus-4-6',
  'deepseek/deepseek-chat', 'cline-free/deepseek-v4.1-flash', 'cline-free/',
  'CLine-Free/x', 'cline-free', 'xcline-free/y', ...protoKeys, ...fnKeys,
  '0', '1e3', '  gpt-5  ', 'gpt-5/x/y', '/', 'a/', '/a', 'a/b/c',
  {}, [], [1, 2], ['/'], ['a', '/'], { toString: undefined }, { valueOf: 5 },
  { toString: 'x' }, { toString: null }, { valueOf: 'x' },
  new Map(), new Set([1]), /re/gi, 5n, -5n, 0n,
  Buffer.from('cline-free/x'), Buffer.from([47]), Buffer.from([0xff]),
  new Uint8Array([47]), new Uint8Array([]), new Uint8Array([53]),
  '💥', 'lone\uD800surrogate', 'gpt-5\u0000', 'ſ', 'K', 'İ', 'ı', 'ß',
  'gpt-5.6', 'gpt-6', 'codex-mini-latest', 'minimax-m2.5',
];
const providers = [
  undefined, null, true, false, 0, '', 'gh', 'tokenrouter', 'GH', 'gh ',
  ' openai', 'openai', ...protoKeys, ...fnKeys,
  {}, [], { toString: undefined }, { toString: 'x' }, { valueOf: 5 },
  5n, Buffer.from('gh'), '💥', 'lone\uD800', 'gh/x',
];
const patterns = [
  undefined, null, true, false, 0, '', '*', '**', 'a*b', 'codex-*', '*-free',
  'gpt-*', 'claude-*', 'a.c', 'a+c', 'a?c', 'a^c', 'a$c', 'a(c)', 'a[c]',
  'a{c}', 'a|c', 'a\\c', '💥*', '*\uD800', '  *  ', '.+', '.*',
  {}, [], [1], { toString: undefined }, { toString: 'x' }, 5n, -5n,
  Buffer.from('a*'), new Uint8Array([42]), 'x*y*z', '*a*b*',
];
const costs = [
  undefined, null, true, false, 0, -0, 1, -1, 1.005, 0.125, 2.675, 1.25,
  0.045, 5, -2.5, 1e21, 1e20, 999999999999999900000, 123456789.123,
  NaN, Infinity, -Infinity, '', ' ', '5', '-5', 'abc', '0x10', '1e3',
  'Infinity', '-Infinity', '0b101', '0o17', '010', ' 5 ', '\t5\n',
  [], [5], [1, 2], [null], {}, { valueOf: 5 }, { toString: 'x' },
  { toString: undefined }, new Map(), new Set(), /re/, 5n, -5n, 0n,
  Buffer.from('5'), Buffer.from([53]), new Uint8Array([53]),
  '💥', 'lone\uD800',
];
const tokVals = [
  undefined, null, false, 0, '', 'x', 5, true, [], [1], {},
  { prompt_tokens: 1000 }, { input_tokens: 2000 },
  { prompt_tokens: 0, input_tokens: 5 }, { prompt_tokens: '1000' },
  { prompt_tokens: NaN }, { prompt_tokens: -5 }, { prompt_tokens: Infinity },
  { prompt_tokens: 100, cached_tokens: 50, cache_creation_input_tokens: 25 },
  { completion_tokens: 500, output_tokens: 300 }, { reasoning_tokens: 100 },
  { cached_tokens: -10 }, { cache_read_input_tokens: 40 },
  { prompt_tokens: 10n }, { prompt_tokens: 10n, cached_tokens: 5n },
  { prompt_tokens: 10n, cached_tokens: 5 }, { cached_tokens: -5n },
  { reasoning_tokens: -5n }, { prompt_tokens: 'x' }, { prompt_tokens: {} },
  { prompt_tokens: [] }, { prompt_tokens: null, input_tokens: undefined },
  { prompt_tokens: true }, { prompt_tokens: [5] }, { prompt_tokens: [1, 2] },
  { prompt_tokens: ' 100 ' }, { prompt_tokens: '0x10' },
  new Map(), new Set([1]), Buffer.from('100'), new Uint8Array([53]),
  '💥', 'lone\uD800',
];
const priceVals = [
  undefined, null, false, 0, '', {}, [], [1],
  { input: 3, output: 15 },
  { input: 3, output: 15, cached: 0.3, reasoning: 15, cache_creation: 3.75 },
  { input: '3', output: '15' }, { input: 0, output: 0 }, { input: -1, output: -2 },
  { input: NaN }, { input: Infinity }, { input: -Infinity },
  { cached: 0, input: 5 }, { reasoning: 0, output: 7 },
  { cache_creation: 0, input: 9 }, { cached: 'x', input: 5 },
  { input: 5n }, { output: 5n }, { input: {} }, { input: [] },
  { input: true }, { input: null, output: undefined },
  { input: 1e-3, output: 1e3, cached: 0, reasoning: 0, cache_creation: 0 },
  new Map(), Buffer.from('3'), '💥', 'lone\uD800',
];

// ---- isFreeModel / formatCost (1 arg) ----
for (const m of models.filter((v) => !hasDate(v))) {
  push('isFreeModel', [stripDate(m)]);
  push('formatCost', [stripDate(m)]);
}
// $date allowed in formatCost (numeric path only).
push('formatCost', [{ $date: 'Invalid' }]);
push('formatCost', [{ $date: '2020-01-01T00:00:00.000Z' }]);

// ---- matchPattern (pattern may be anything; model no dates) ----
for (const p of patterns.filter((v) => !hasDate(v))) {
  for (const m of models.filter((v) => !hasDate(v)).slice(0, 45)) {
    push('matchPattern', [stripDate(p), stripDate(m)]);
  }
}

// ---- getPricingForModel (provider × model grid, no dates) ----
const mSafe = models.filter((v) => !hasDate(v));
for (const p of providers.filter((v) => !hasDate(v))) {
  for (const m of mSafe) {
    push('getPricingForModel', [stripDate(p), stripDate(m)]);
  }
}
// $date in lookup-key position is excluded (tz-bound); include in model only
// where it never reaches a key — skip entirely for safety.

// ---- calculateCostFromTokens ----
for (const t of tokVals) {
  for (const p of priceVals) {
    push('calculateCostFromTokens', [t, p]);
  }
}

// ---- getDefaultPricing (no args) ----
push('getDefaultPricing', []);

writeFileSync('inputs.jsonl', lines.join('\n') + '\n');
console.log('wrote', lines.length, 'cases');
