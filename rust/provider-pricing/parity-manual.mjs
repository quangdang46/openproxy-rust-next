// Manual parity harness: original pricing.js vs adapter.
// Requires .pricing.orig.js next to the adapter.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/providers/.pricing.orig.js');
const adapter = await import('../../js/9router/open-sse/providers/pricing.js');

let pass = 0, fail = 0;
const fails = [];

// Normalize function values to {"$function": name} so real proto members and
// the port's markers compare equal; plain objects pass through.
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
  if (!v.isWellFormed?.() ?? true) {}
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
function check(name, got, want) {
  if (eq(got, want)) { pass++; return; }
  fail++;
  if (fails.length < 20) fails.push({ name, got: JSON.stringify(got)?.slice(0, 300), want: JSON.stringify(want)?.slice(0, 300) });
}

const models = [
  undefined, null, true, false, 0, -0, 1, 1.5, NaN, Infinity, -Infinity,
  '', ' ', 'gpt-5', 'GPT-5', 'claude-sonnet-4-6', 'deepseek/deepseek-chat',
  'cline-free/deepseek-v4.1-flash', 'cline-free/', 'CLine-Free/x',
  'toString', '__proto__', 'constructor', 'hasOwnProperty', 'valueOf',
  'call', 'apply', 'bind', 'length', 'name', 'prototype', 'arguments',
  'caller', '0', '1e3', '  gpt-5  ', 'gpt-5/x/y', '/', 'a/', '/a',
  {}, [], [1, 2], ['/'], ['a', '/'], { toString: undefined }, { valueOf: 5 },
  { toString: 'x' }, new Date(0), new Date('invalid'), new Map(), new Set([1]),
  Buffer.from('cline-free/x'), Buffer.from([47]), Buffer.from([0xff]),
  new Uint8Array([47]), new Uint8Array([]), /re/gi, 5n, -5n, 0n,
  '💥', 'lone\uD800surrogate', 'gpt-5\u0000', '\u017f', '\u212a',
];
const providers = [
  undefined, null, true, false, 0, '', 'gh', 'tokenrouter', 'GH', 'openai',
  'toString', '__proto__', 'constructor', 'hasOwnProperty', 'valueOf',
  'call', 'apply', 'prototype', 'length', 'name', 'arguments', 'caller',
  {}, [], { toString: undefined }, { toString: 'x' }, new Date(0), 5n,
  Buffer.from('gh'), '💥', 'lone\uD800',
];

for (const [i, m] of models.entries()) {
  check(`isFreeModel[${i}]`, outcome(adapter.isFreeModel, m), outcome(orig.isFreeModel, m));
}
for (const [i, p] of providers.entries()) {
  for (const [j, m] of models.entries()) {
    check(`getPricing[${i}][${j}]`,
      outcome(adapter.getPricingForModel, p, m), outcome(orig.getPricingForModel, p, m));
  }
}

const patterns = [
  undefined, null, true, false, 0, '', '*', '**', 'a*b', 'codex-*', '*-free',
  'gpt-*', 'claude-*', 'a.c', 'a+c', 'a?c', 'a^c', 'a$c', 'a(c)', 'a[c]',
  'a{c}', 'a|c', 'a\\c', '💥*', '*\uD800', '  *  ', '.+', '.*',
  {}, [], { toString: undefined }, new Date(0), 5n, Buffer.from('a*'),
];
for (const [i, p] of patterns.entries()) {
  for (const [j, m] of models.slice(0, 40).entries()) {
    check(`matchPattern[${i}][${j}]`,
      outcome(adapter.matchPattern, p, m), outcome(orig.matchPattern, p, m));
  }
}

const costs = [
  undefined, null, true, false, 0, -0, 1, -1, 1.005, 0.125, 2.675, 1e21,
  1e20, 999999999999999900000, NaN, Infinity, -Infinity, '', ' ', '5',
  'abc', '0x10', [], [5], [1, 2], {}, { valueOf: 5 }, { toString: 'x' },
  new Date(0), 5n, -5n, 0n, Buffer.from('5'), new Uint8Array([53]), /re/,
  '💥', 'lone\uD800', '1e3', '-2.5',
];
for (const [i, c] of costs.entries()) {
  check(`formatCost[${i}]`, outcome(adapter.formatCost, c), outcome(orig.formatCost, c));
}

const tokObjs = [
  undefined, null, false, 0, '', 'x', 5, true, [], [1], {},
  { prompt_tokens: 1000 }, { input_tokens: 2000 }, { prompt_tokens: 0, input_tokens: 5 },
  { prompt_tokens: '1000' }, { prompt_tokens: NaN }, { prompt_tokens: -5 },
  { prompt_tokens: 100, cached_tokens: 50, cache_creation_input_tokens: 25 },
  { completion_tokens: 500, output_tokens: 300 },
  { reasoning_tokens: 100 }, { cached_tokens: -10 },
  { prompt_tokens: 10n }, { prompt_tokens: 10n, cached_tokens: 5n },
  { prompt_tokens: 10n, cached_tokens: 5 },
  { prompt_tokens: 'x' }, { prompt_tokens: {} }, { prompt_tokens: [] },
  { prompt_tokens: null, input_tokens: undefined },
];
const priceObjs = [
  undefined, null, false, 0, '', {}, [],
  { input: 3, output: 15 }, { input: 3, output: 15, cached: 0.3, reasoning: 15, cache_creation: 3.75 },
  { input: '3', output: '15' }, { input: 0, output: 0 },
  { input: NaN }, { input: Infinity }, { input: -1 },
  { cached: 0, input: 5 }, { reasoning: 0, output: 7 },
  { input: 5n }, { input: {} },
];
for (const [i, t] of tokObjs.entries()) {
  for (const [j, p] of priceObjs.entries()) {
    check(`calcCost[${i}][${j}]`,
      outcome(adapter.calculateCostFromTokens, t, p),
      outcome(orig.calculateCostFromTokens, t, p));
  }
}

// getDefaultPricing — deep compare once.
check('getDefaultPricing',
  outcome(adapter.getDefaultPricing), outcome(orig.getDefaultPricing));

// Table consts — spot check shape equality.
for (const name of ['MODEL_PRICING', 'PROVIDER_PRICING', 'PATTERN_PRICING', 'FREE_MODEL_NAMESPACES', 'ZERO_PRICING']) {
  check(`const ${name}`, norm(adapter[name]), norm(orig[name]));
}

console.log(`${pass}/${pass + fail} parity checks passed`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
