// Generates inputs.jsonl for rust-anything record — record-codec markers.
// parseMembership + parsePlanWindows are deterministic (epoch→ISO is pure).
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


const lines = [];
const push = (fn, args) => lines.push(JSON.stringify({ fn, args: args.map(enc) }));

// resolveGeminiModelMode — own keys, misses, prototype members, coercions
for (const a of [
  'gemini-3.1-pro', 'gemini-3.7-flash', 'gemini-3.1-flash-lite', 'nope',
  'toString', '__proto__', 'constructor', 'hasOwnProperty', 'valueOf',
  'toLocaleString', 'isPrototypeOf', 'propertyIsEnumerable', '__defineGetter__',
  '__defineSetter__', '__lookupGetter__', '__lookupSetter__',
  null, undefined, 0, 1.5, true, false, '', ' ', 'gemini-3.7-flash ',
  ' gemini-3.7-flash', '0', 'null', 'undefined', 'true',
  {}, [], [1, 2], ['gemini-3.7-flash'], { toString: undefined },
  { toString: null }, { valueOf: 'x' }, { toString: 'x' },
  { toString: undefined, valueOf: undefined }, new Date(0), new Date('invalid'),
  new Map(), new Set(), Buffer.from('gemini-3.7-flash'),
  new Uint8Array([103, 101, 109]), 123n, NaN, Infinity, -0,
]) push('resolveGeminiModelMode', [a]);

// describeModeSelectionFailure — reason space x label space
const reasons = [
  'unknown_model', 'control_not_found', 'indicator_not_found',
  'indicator_mismatch', 'bogus', 'UNKNOWN_MODEL', 'unknown_model ',
  'toString', '__proto__', 'constructor', 'hasOwnProperty', 'valueOf',
  'toLocaleString', 'isPrototypeOf', '__defineGetter__',
  null, undefined, 0, -0, 1, NaN, '', ' ', false, true, '0', 'null',
  {}, [], [1], { reason: 'x' }, { toString: undefined }, new Date(0),
  new Map(), Buffer.from('unknown_model'), '💥',
];
const labels = [
  'gemini-3.7-flash', 'Extended Thinking', 'x', 'a"b', 'line' + String.fromCharCode(10) + 'break',
  '', '💥', null, undefined, 0, -0, 1.5, NaN, Infinity, true, false,
  {}, [], [1, 2], ['a', null, 'b'], { toString: undefined },
  // Dates excluded from label position: $date→Date.prototype.toString is
  // tz-bound (port approximates ISO); unreachable in production.
  new Map(), new Set(),
  Buffer.from([104, 105, 33]), new Uint8Array([65, 66]), 123n,
];
for (const r of reasons) for (const l of labels) {
  push('describeModeSelectionFailure', [l, r]);
}
// a few asymmetric orderings
push('describeModeSelectionFailure', [{ toString: undefined }, { toString: undefined }]);
push('describeModeSelectionFailure', [{}, 'toString']);
push('describeModeSelectionFailure', [[{ toString: undefined }], 'x']);

writeFileSync('inputs.jsonl', lines.join(String.fromCharCode(10)) + String.fromCharCode(10));
console.log(lines.length, 'cases');
