// Fuzz parity: random envelope-ish bodies + provider strings through both impls.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/shared/.clineEnvelope.orig.js');
const adapter = await import('../../js/9router/open-sse/shared/clineEnvelope.js');

let seed = 0x51ed270b;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

function outcome(fn, body, provider) {
  try { return { ok: true, value: fn(body, provider) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}

const providerPool = ['cline', 'clinepass', 'cl', 'deepseek', '', 'CLINE',
  'cline ', 'x', '__proto__', 'constructor', null, undefined, 0, 5, true,
  {}, [], 'a'.repeat(ri(20) + 1)];
const scalarPool = [undefined, null, true, false, 0, -0, 1, -1, 0.5, NaN,
  Infinity, -Infinity, '', ' ', 'x', 'true', '0', [], {}, 10n, 0n,
  'lone\uD800', new Date(0), new Map(), new Set(), new Uint8Array(2)];

function randValue(depth) {
  if (depth <= 0 || rand() < 0.4) return pick(scalarPool);
  if (rand() < 0.5) {
    const n = ri(4);
    return Array.from({ length: n }, () => randValue(depth - 1));
  }
  const o = {};
  const keys = ['success', 'data', 'id', 'choices', 'usage', 'extra', ''];
  const n = ri(4);
  for (let i = 0; i < n; i++) o[pick(keys) + (ri(3) ? '' : String(ri(9)))] = randValue(depth - 1);
  if (rand() < 0.15) o.success = pick([true, false, 'true', 1, null]);
  if (rand() < 0.15) o.data = randValue(depth - 1);
  return o;
}

const N = 60000;
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const body = rand() < 0.75 ? randValue(3) : pick(scalarPool);
  const provider = pick(providerPool);
  const got = outcome(adapter.unwrapClineEnvelope, body, provider);
  const want = outcome(orig.unwrapClineEnvelope, body, provider);
  if (eq(got, want)) { pass++; continue; }
  fail++;
  if (fails.length < 10)
    fails.push({ i, body: JSON.stringify(body)?.slice(0, 200), provider, got, want });
}
console.log(`fuzz parity: ${pass}/${N} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
