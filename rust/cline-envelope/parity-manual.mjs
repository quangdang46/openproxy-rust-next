// Manual parity harness: original clineEnvelope.js vs Rust adapter.
// Replays every inputs.jsonl case plus marker-type edge cases (Map, Set,
// Date, bytes, bigint, ill-formed strings) that plain JSON can't express.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const orig = await import('../../js/9router/open-sse/shared/.clineEnvelope.orig.js');
const adapter = await import('../../js/9router/open-sse/shared/clineEnvelope.js');

let pass = 0, fail = 0;
const fails = [];

function outcome(arg0, arg1) {
  try { return { ok: true, value: adapter.unwrapClineEnvelope(arg0, arg1) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function want(arg0, arg1) {
  try { return { ok: true, value: orig.unwrapClineEnvelope(arg0, arg1) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}
function check(tag, body, provider) {
  const got = outcome(body, provider);
  const w = want(body, provider);
  if (eq(got, w)) { pass++; return; }
  fail++;
  if (fails.length < 20) fails.push({ tag, provider, body: String(body)?.slice(0, 200), got, want: w });
}

// 1) replay the recorded curated inputs verbatim (marker-revived)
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
const inputs = readFileSync(new URL('./inputs.jsonl', import.meta.url), 'utf8')
  .trim().split('\n').map((l) => JSON.parse(l));
for (const c of inputs) {
  const [body, provider] = c.args.map(revive);
  check('inputs', body, provider);
}

// 2) provider matrix on a canonical envelope
const inner = { id: 'm', choices: [1], usage: { t: 2 } };
const env = { success: true, data: inner };
const providers = ['cline', 'clinepass', 'cl', 'CLINE', 'cline ', ' deepseek',
  'deepseek', '', ' ', '__proto__', 'constructor', 'toString', 'hasOwnProperty',
  'valueOf', 'clinepassx', null, undefined, 0, 5, true, {}, [], ['cline']];
for (const p of providers) check('provider-matrix', env, p);

// 3) body type matrix on opted-in provider
const bodies = [
  undefined, null, 0, -0, NaN, Infinity, -Infinity, '', 'x', ' ', false, true,
  5, 1.5, 10n, 0n, [], [1], [[2]], {}, { success: true }, { success: true, data: undefined },
  { success: true, data: null }, { success: true, data: {} },
  { success: true, data: [] }, { success: true, data: [null] },
  { success: true, data: 's' }, { success: true, data: 0 }, { success: true, data: -0 },
  { success: true, data: NaN }, { success: true, data: Infinity },
  { success: true, data: false }, { success: true, data: 10n }, { success: true, data: 0n },
  { success: true, data: new Date(0) }, { success: true, data: new Map() },
  { success: true, data: new Set() }, { success: true, data: new Uint8Array(0) },
  { success: true, data: Buffer.alloc(0) },
  { success: true, data: 'lone\uD800' }, { success: true, data: '\uD800x' },
  { success: false, data: inner }, { success: 'true', data: inner },
  { success: 1, data: inner }, { success: null, data: inner },
  { success: undefined, data: inner }, { success: true, data: inner, extra: 9 },
  { data: inner }, { success: true, data: { success: true, data: { deep: 1 } } },
  { get success() { return true; }, data: inner },           // getter body
  Object.assign(Object.create({ success: true }), { data: inner }), // inherited success
  new Date('2020-01-01'), new Map([['success', true], ['data', inner]]),
  new Uint8Array([1, 2]), Buffer.from('hi'), 'lone\uD800body', 123n,
];
for (const b of bodies) for (const p of ['cline', 'clinepass', 'cl']) check('body-matrix', b, p);

// 4) key-order / extra-prop fidelity on returned data
check('key-order', { success: true, data: { z: 1, a: 2, m: [3] } }, 'cline');
check('data-is-array-like', { success: true, data: { length: 1, 0: 'x' } }, 'cline');

console.log(`manual parity: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
