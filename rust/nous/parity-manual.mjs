// Manual parity harness: original .nous.orig.js vs Rust adapter (nous.js).
// Replays every curated inputs.jsonl case plus marker-type edge cases
// (bigint, Date, Map, Set, bytes, ill-formed strings) that JSON inputs can't
// express directly.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const orig = await import('../../js/9router/open-sse/services/.nous.orig.js');
const adapter = await import('../../js/9router/open-sse/services/nous.js');

const FNS = [
  'normalizeNousModels',
  'normalizeNousFreeModels',
  'createNousApiKeyProbe',
  'isNousApiKeyAccepted',
  'getNousApiKeyValidationError',
];

let pass = 0, fail = 0;
const fails = [];

function outcome(fn, arg) {
  try {
    return { ok: true, value: fn(arg) };
  } catch (e) {
    return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) };
  }
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}
function check(tag, fnName, arg) {
  const got = outcome(adapter[fnName], arg);
  const want = outcome(orig[fnName], arg);
  if (eq(got, want)) { pass++; return; }
  fail++;
  if (fails.length < 20) fails.push({ tag, fn: fnName, arg: JSON.stringify(arg)?.slice(0, 300), got, want });
}

// 1) replay the recorded curated inputs verbatim
const inputs = readFileSync(new URL('./inputs.jsonl', import.meta.url), 'utf8')
  .trim().split('\n').map((l) => JSON.parse(l));
for (const c of inputs) {
  // inputs.jsonl args are already wire-encoded ($markers); revive them the
  // same way index.cjs does for a plain JSON parse is NOT what we want — the
  // orig functions expect real JS values. Decode markers here.
  const revive = (v) => Array.isArray(v) ? v.map(revive)
    : v && typeof v === 'object'
      ? (v.$undefined !== undefined ? undefined
        : v.$utf16 ? String.fromCharCode(...v.$utf16)
        : v.$num !== undefined ? Number(v.$num)
        : v.$bigint !== undefined ? BigInt(v.$bigint)
        : v.$date !== undefined ? new Date(v.$date)
        : v.$map ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
        : v.$set ? new Set(v.$set.map(revive))
        : v.$bytes ? new Uint8Array(v.$bytes)
        : v.$buffer ? Buffer.from(v.$buffer)
        : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)])))
      : v;
  for (const [i, a] of c.args.entries()) c.args[i] = revive(a);
  check(`input#${inputs.indexOf(c)}`, c.fn, c.args[0]);
}

// 2) marker edge cases JSON inputs can't carry
const markerArgs = [
  5n, 0n, -3n, 250n, 401n,
  new Date('2026-01-02T03:04:05Z'), new Date(NaN),
  new Map([['a', 1]]), new Set([1, 2]),
  new Uint8Array([104, 105]), Buffer.from([104, 105]),
  'lone\uD800surrogate', '\uD800', 'a\uDC00b',
];
for (const a of markerArgs) {
  for (const fn of FNS) check(`marker ${String(a).slice(0, 40)}`, fn, a);
}
// marker args nested inside payloads
const nested = [
  [{ id: 'x', context_length: 5n }],
  [{ id: 'x', context_length: new Date(0) }],
  [{ id: 'x', pricing: { prompt: 0n, completion: 0 } }],
  [{ id: 'x', architecture: { output_modalities: ['text'] }, name: 5n }],
  { data: [{ id: 'k', context_length: '250000', pricing: { prompt: 0, completion: 0 } }] },
];
for (const a of nested) {
  for (const fn of ['normalizeNousModels', 'normalizeNousFreeModels']) check(`nested`, fn, a);
}

console.log(`parity-manual: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f, null, 1));
process.exit(fail ? 1 : 0);
