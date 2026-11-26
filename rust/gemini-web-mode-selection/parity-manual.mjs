// Manual parity harness: original modeSelection.js vs adapter.
// Requires .modeSelection.orig.js next to the adapter.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/executors/gemini-web/.modeSelection.orig.js');
const adapter = await import('../../js/9router/open-sse/executors/gemini-web/modeSelection.js');

let pass = 0, fail = 0;
const fails = [];

// deepStrictEqual covers RegExp (source+flags) and function identity —
// $aliasproto/$regexp revive returns the real Object.prototype member /
// a real RegExp, so identity comparisons hold.
function outcome(fn, ...args) {
  try { return { ok: true, value: fn(...args) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}
function check(name, got, want) {
  if (eq(got, want)) { pass++; return; }
  fail++;
  if (fails.length < 15) fails.push({ name, got: String(got).slice(0, 200), want: String(want).slice(0, 200) });
}

const ids = [
  undefined, null, true, false, 0, -0, 1, 1.5, NaN, Infinity, '', ' ',
  'gemini-3.1-pro', 'gemini-3.7-flash', 'gemini-3.1-flash-lite',
  'Gemini-3.7-Flash', ' gemini-3.7-flash ', 'gemini-3.1-pro ',
  'nope', 'toString', '__proto__', 'constructor', 'hasOwnProperty',
  'valueOf', 'toLocaleString', '__defineGetter__', '__defineSetter__',
  '__lookupGetter__', '__lookupSetter__', 'isPrototypeOf',
  'propertyIsEnumerable', 'isDefault', 'id', 'toggleSelector',
  'expectedIndicatorPattern', '0', '1', '1.5', 'true', 'false',
  'null', 'undefined', '[object Object]',
  {}, { toString: undefined }, [], [1, 2], ['gemini-3.7-flash'],
  new Date(0), new Map(), new Set(), Buffer.from('gemini-3.7-flash'),
  new Uint8Array([103, 101, 109]), 'gemini-3.1-flash-lite\u0000',
  '💥', 'gemini-3.7-flash\uD800',
];
for (const [i, id] of ids.entries()) {
  check(`resolve[${i}]`,
    outcome(adapter.resolveGeminiModelMode, id), outcome(orig.resolveGeminiModelMode, id));
}

const reasons = [
  undefined, null, true, false, 0, -0, 1, NaN, '', ' ', 'x',
  'unknown_model', 'control_not_found', 'indicator_not_found',
  'indicator_mismatch', 'UNKNOWN_MODEL', 'unknown_model ', ' unknown_model',
  'toString', '__proto__', 'constructor', 'hasOwnProperty', 'valueOf',
  'toLocaleString', 'isPrototypeOf', 'propertyIsEnumerable',
  '__defineGetter__', '__lookupGetter__', '0', 'null', 'undefined',
  {}, [], [1], { reason: 'x' }, new Map([['a', 1]]), new Date(0),
  Buffer.from('unknown_model'), '💥', 'unknown_model\uD800',
];
const labels = [
  undefined, null, true, false, 0, -0, 1.5, NaN, Infinity, '', ' ',
  'gemini-3.7-flash', 'Extended Thinking', 'a"b', 'line\nbreak',
  {}, [], [1, 2], ['a', 'b'], [null, undefined, 'x'],
  { toString: undefined },
  // Dates excluded from label position: $date→toString is tz-bound (see spec).
  new Map([['k', 'v']]), new Set([1]),
  Buffer.from([104, 105, 33]), Buffer.from([0xff, 0xfe]),
  new Uint8Array([65, 66, 67]), new Uint8Array([]),
  '💥', 'lone\uD800surrogate', 123n,
];
for (const [i, r] of reasons.entries()) {
  for (const [j, l] of labels.entries()) {
    check(`describe r[${i}] l[${j}]`,
      outcome(adapter.describeModeSelectionFailure, l, r),
      outcome(orig.describeModeSelectionFailure, l, r));
  }
}

console.log(`${pass}/${pass + fail} parity checks passed`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
